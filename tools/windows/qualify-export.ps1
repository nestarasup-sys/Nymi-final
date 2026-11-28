param(
  [Parameter(Mandatory=$true)][string]$Project,
  [Parameter(Mandatory=$true)][string]$FFmpeg,
  [Parameter(Mandatory=$true)][string]$OutputDirectory,
  [int]$First=0,[int]$End=6000,[ValidateSet(24,30)][int]$Fps=30,[ValidateRange(1,20)][int]$Runs=5
)
$ErrorActionPreference='Stop'
$root=Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$cpu=Get-CimInstance Win32_Processor | Select-Object Name,NumberOfCores,NumberOfLogicalProcessors
if(-not ($cpu.Name -match "Ryzen 5 4600G")){throw "Expected Ryzen 5 4600G for target qualification"}
$os=Get-CimInstance Win32_OperatingSystem | Select-Object BuildNumber,OSArchitecture,TotalVisibleMemorySize
if(-not [Environment]::Is64BitOperatingSystem -or [int]$os.BuildNumber -lt 22000){throw "Windows 11 x64 required"}
$gpu=Get-CimInstance Win32_VideoController | Where-Object { $_.Name -match 'RX 7600' -and $_.Name -notmatch '7600 XT' } | Select-Object Name,DriverVersion
if(-not $gpu){throw 'RX 7600 not detected; this is a physical qualification script'}
$Project=(Resolve-Path $Project).Path
$FFmpeg=(Resolve-Path $FFmpeg).Path
New-Item -ItemType Directory -Path $OutputDirectory -ErrorAction Stop | Out-Null
$out=(Resolve-Path $OutputDirectory).Path
cargo build --locked --release --features gpu --manifest-path "$root/product/Cargo.toml" --target x86_64-pc-windows-msvc --bin project-cli
if($LASTEXITCODE -ne 0){throw 'build failed'}
$cli="$root/product/target/x86_64-pc-windows-msvc/release/project-cli.exe"
if($First -lt 0 -or $End -le $First){throw 'Invalid export range'}
$expectedFrames=[long][Math]::Ceiling(($End-$First)*$Fps/30.0)
$expectedSamples=$expectedFrames*48000/$Fps
function Get-GroupWorkingSet([int]$RootPid){
  # Snapshot sampled direct/indirect descendants, no names/paths persisted. Approximate sum; shared pages may be counted twice.
  $all=Get-CimInstance Win32_Process -Property ProcessId,ParentProcessId,WorkingSetSize
  $ids=[System.Collections.Generic.HashSet[uint32]]::new();[void]$ids.Add([uint32]$RootPid)
  do {$old=$ids.Count;foreach($item in $all){if($ids.Contains([uint32]$item.ParentProcessId)){[void]$ids.Add([uint32]$item.ProcessId)}}}while($old -ne $ids.Count)
  $sum=0L;foreach($item in $all){if($ids.Contains([uint32]$item.ProcessId)){$sum+=[long]$item.WorkingSetSize}}
  return $sum
}
$results=@()
$previous=$env:NYMI_GPU_BACKEND
try {
$env:NYMI_GPU_BACKEND='dx12'
$pairs=@(@('cpu','cpu'),@('cpu','dx12'),@('amf','dx12'))
for($run=0;$run -lt $Runs;$run++){
for($i=0;$i -lt $pairs.Count;$i++){
  $pair=$pairs[($i+$run)%$pairs.Count]
  $name="$($pair[0])-$($pair[1])-run-$($run+1)"
  $report=Join-Path $out "$name.json"
  $stderr=Join-Path $out "$name.stderr.txt"
  $dest=Join-Path $out "$name.mp4"
  $p=Start-Process -FilePath $cli -ArgumentList @('export',('"{0}"' -f $Project),('"{0}"' -f $FFmpeg),('"{0}"' -f $dest),$First,$End,$Fps,$pair[0],$pair[1]) -RedirectStandardOutput $report -RedirectStandardError $stderr -PassThru -NoNewWindow
  $peak=0L;$groupPeak=0L;$groupSamples=0
  while(-not $p.HasExited){$p.Refresh();if(-not $p.HasExited){$peak=[Math]::Max($peak,$p.WorkingSet64);$groupPeak=[Math]::Max($groupPeak,(Get-GroupWorkingSet $p.Id));$groupSamples++};Start-Sleep -Milliseconds 1000}
  $p.WaitForExit()
  $valid=$false
  $errorText=$null
  try {
    if($p.ExitCode -ne 0){throw 'Export process failed'}
    $r=Get-Content -LiteralPath $report -Raw | ConvertFrom-Json
    $actualHash=(Get-FileHash -LiteralPath $dest -Algorithm SHA256).Hash.ToLowerInvariant()
    $expectedCodec=if($pair[0] -eq 'cpu'){'OpenH264'}else{'Amf'}
    $expectedBackend=if($pair[1] -eq 'cpu'){'Cpu'}else{'Dx12'}
    if($r.frames -ne $expectedFrames -or $r.audio_samples -ne $expectedSamples -or $r.width -ne 1920 -or $r.height -ne 1080 -or $r.options.first -ne $First -or $r.options.end -ne $End -or $r.options.fps -ne $Fps -or $r.options.codec -ne $expectedCodec -or $r.options.backend -ne $expectedBackend -or $r.output_sha256 -ne $actualHash -or $r.output_bytes -ne (Get-Item -LiteralPath $dest).Length){throw 'Report mismatch'}
    $valid=$true
  }catch{$errorText='Export or report validation failed; inspect local stderr and report'}
  $results+=@{case=$name;run=$run+1;exitCode=$p.ExitCode;valid=$valid;error=$errorText;peakProjectWorkingSetBytes=$peak;peakGroupWorkingSetBytes=$groupPeak;groupSamples=$groupSamples;report=(Split-Path -Leaf $report);file=(Split-Path -Leaf $dest);note='Group working set sampled, shared pages may be double counted; DXGI report observes project process only'}

}}
# Compare encoded video streams against the first CPU reference; quality metrics are diagnostic, not an acceptance threshold.
$reference=$results | Where-Object {$_.valid -and $_.case -eq 'cpu-cpu-run-1'} | Select-Object -First 1
if($reference){
  foreach($entry in $results | Where-Object {$_.valid}){
    $quality=@{}
    foreach($metric in @('ssim','psnr')){
      $log=Join-Path $out "$($entry.case)-$metric.txt"
      $cmd=@('-hide_banner','-nostdin','-v','info','-i',(Join-Path $out $reference.file),'-i',(Join-Path $out $entry.file),'-lavfi',"[0:v][1:v]$metric",'-an','-f','null','-')
      & $FFmpeg @cmd 2> $log
      $quality[$metric]=@{exitCode=$LASTEXITCODE;log=(Split-Path -Leaf $log)}
    }
    $entry.quality=$quality
  }
}
@{cpu=$cpu;gpu=$gpu;os=$os;fps=$Fps;first=$First;end=$End;runs=$Runs;results=$results;note='Rotating order; group RAM sampled; SSIM/PSNR of decoded video versus first CPU run, not proof of legacy equivalence. Reports remain local.'}|ConvertTo-Json -Depth 8|Set-Content (Join-Path $out 'qualification.json')
Get-Content (Join-Path $out 'qualification.json')
if(@($results | Where-Object { -not $_.valid }).Count -gt 0){throw 'At least one export case failed; qualification incomplete'}

} finally { $env:NYMI_GPU_BACKEND=$previous }
