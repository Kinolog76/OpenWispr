param([Parameter(Mandatory)][ValidateSet('x64', 'arm64', 'openmp')][string]$Architecture)

$ErrorActionPreference = 'Stop'
if (!$env:VCToolsRedistDir) { throw 'The Visual Studio developer environment is required.' }

if ($Architecture -eq 'openmp') {
    $runtime = @(Get-ChildItem -LiteralPath (Join-Path $env:VCToolsRedistDir 'x64') -Directory -Filter 'Microsoft.VC*.OpenMP')
    if ($runtime.Count -ne 1) { throw 'Expected one redistributable x64 OpenMP runtime.' }
    $destination = New-Item -ItemType Directory -Force -Path 'dist/runtime-openmp'
    Copy-Item -LiteralPath (Join-Path $runtime[0].FullName 'vcomp140.dll') -Destination $destination.FullName
    return
}

$runtime = @(Get-ChildItem -LiteralPath (Join-Path $env:VCToolsRedistDir $Architecture) -Directory -Filter 'Microsoft.VC*.CRT')
if ($runtime.Count -ne 1) { throw "Expected one redistributable C++ runtime for $Architecture." }

$destination = New-Item -ItemType Directory -Force -Path "dist/runtime-$Architecture"
Copy-Item -Path (Join-Path $runtime[0].FullName '*.dll') -Destination $destination.FullName
foreach ($dll in 'msvcp140.dll', 'vcruntime140.dll') {
    if (!(Test-Path -LiteralPath (Join-Path $destination.FullName $dll))) {
        throw "Missing $dll in the $Architecture installer runtime."
    }
}
