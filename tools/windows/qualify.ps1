# Local Full HD qualification. No uploads or machine/user identifiers.
param(
  [Parameter(Mandatory=$true)][string]$Renderer,
  [Parameter(Mandatory=$true)][string]$Cpp,
  [Parameter(Mandatory=$true)][string]$DxgiProbe,
  [string]$Output = 'nymi-target-results',
  [ValidateSet('dx12','vulkan')][string]$Backend = 'dx12'
)
$ErrorActionPreference = 'Stop'
if (-not [Environment]::Is64BitOperatingSystem) { throw 'Windows x64 required' }
if (Test-Path -LiteralPath $Output) { throw 'Choose a new output folder' }
New-Item -ItemType Directory -Path $Output | Out-Null
$root = Resolve-Path (Join-Path $PSScriptRoot '../..')
$Renderer = (Resolve-Path -LiteralPath $Renderer).Path
$Cpp = (Resolve-Path -LiteralPath $Cpp).Path
$DxgiProbe = (Resolve-Path -LiteralPath $DxgiProbe).Path
$previous = $env:NYMI_GPU_BACKEND
try {
  $env:NYMI_GPU_BACKEND = $Backend
  & $DxgiProbe | Set-Content -Encoding utf8 (Join-Path $Output 'dxgi.json')
  if ($LASTEXITCODE -ne 0) { throw 'DXGI probe failed' }
  & $Renderer --adapter-probe | Set-Content -Encoding utf8 (Join-Path $Output 'adapter.txt')
  if ($LASTEXITCODE -ne 0) { throw 'Physical RX 7600 verification failed' }
  $cpu = Get-CimInstance Win32_Processor | Select-Object Name,NumberOfCores,NumberOfLogicalProcessors
  $gpu = Get-CimInstance Win32_VideoController | Select-Object Name,DriverVersion
  $os = Get-CimInstance Win32_OperatingSystem | Select-Object BuildNumber,OSArchitecture,TotalVisibleMemorySize
  [ordered]@{scope='local user-run hardware qualification';cpu=$cpu;gpu=$gpu;os=$os;backend=$Backend} | ConvertTo-Json -Depth 5 | Set-Content -Encoding utf8 (Join-Path $Output 'hardware.json')
  python (Join-Path $root 'benchmarks/stress_compare.py') --cpp $Cpp --rust $Renderer --scenario 1080p --gpu --require-physical --runs 3 | Set-Content -Encoding utf8 (Join-Path $Output 'fullhd.json')
  if ($LASTEXITCODE -ne 0) { throw 'Full HD parity failed' }
  python (Join-Path $root 'benchmarks/compare_optimizations.py') --rust $Renderer --scenario 1080p --gpu --require-physical --runs 3 | Set-Content -Encoding utf8 (Join-Path $Output 'gpu-paired.json')
  if ($LASTEXITCODE -ne 0) { throw 'GPU paired comparison failed' }
  Write-Host 'Qualification complete. Reports remain local; inspect before sharing.'
} finally {
  $env:NYMI_GPU_BACKEND = $previous
}
