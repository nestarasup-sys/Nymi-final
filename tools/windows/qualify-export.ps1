param(
  [Parameter(Mandatory=$true)][string]$Project,
  [Parameter(Mandatory=$true)][string]$FFmpeg,
  [Parameter(Mandatory=$true)][string]$OutputDirectory,
  [int]$First=0,[int]$End=6000,[ValidateSet(24,30)][int]$Fps=30
)
$ErrorActionPreference='Stop'
$root=Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$cpu=Get-CimInstance Win32_Processor | Select-Object Name,NumberOfCores,NumberOfLogicalProcessors
$gpu=Get-CimInstance Win32_VideoController | Where-Object Name -Match 'RX 7600' | Select-Object Name,DriverVersion
if(-not $gpu){throw 'RX 7600 not detected; this is a physical qualification script'}
$Project=(Resolve-Path $Project).Path
$FFmpeg=(Resolve-Path $FFmpeg).Path
New-Item -ItemType Directory -Path $OutputDirectory -ErrorAction Stop | Out-Null
$out=(Resolve-Path $OutputDirectory).Path
cargo build --locked --release --features gpu --manifest-path "$root/product/Cargo.toml" --target x86_64-pc-windows-msvc --bin project-cli
if($LASTEXITCODE -ne 0){throw 'build failed'}
$cli="$root/product/target/x86_64-pc-windows-msvc/release/project-cli.exe"
$results=@()
foreach($pair in @(@('cpu','cpu'),@('cpu','dx12'),@('amf','dx12'))){
  $name="$($pair[0])-$($pair[1])"
  $report=Join-Path $out "$name.json"
  $stderr=Join-Path $out "$name.stderr.txt"
  $dest=Join-Path $out "$name.mp4"
  $p=Start-Process -FilePath $cli -ArgumentList @('export',('"{0}"' -f $Project),('"{0}"' -f $FFmpeg),('"{0}"' -f $dest),$First,$End,$Fps,$pair[0],$pair[1]) -RedirectStandardOutput $report -RedirectStandardError $stderr -PassThru -NoNewWindow
  $peak=0L
  while(-not $p.HasExited){$p.Refresh();if(-not $p.HasExited){$peak=[Math]::Max($peak,$p.WorkingSet64)};Start-Sleep -Milliseconds 100}
  $results+=@{case=$name;exitCode=$p.ExitCode;peakProjectWorkingSetBytes=$peak;report=(Split-Path -Leaf $report);note='Project process only; FFmpeg child and GPU usage not included'}
}
@{cpu=$cpu;gpu=$gpu;fps=$Fps;first=$First;end=$End;results=$results;note='Single run each; repeat alternating pairs for performance claims. No personal identifiers collected.'}|ConvertTo-Json -Depth 6|Set-Content (Join-Path $out 'qualification.json')
Get-Content (Join-Path $out 'qualification.json')
