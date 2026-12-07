$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or !$env:RUNNER_TEMP) {
    throw 'Run the upgrade test on a disposable GitHub Actions runner. It exercises real per-user installation and startup entries.'
}

function Invoke-Setup([string]$Path, [string[]]$Arguments, [string]$Log) {
    $process = Start-Process -FilePath $Path -ArgumentList ($Arguments + ('/LOG="{0}"' -f $Log)) -Wait -PassThru -WindowStyle Hidden
    if ($process.ExitCode -ne 0) {
        if (Test-Path -LiteralPath $Log) { Get-Content -LiteralPath $Log -Tail 45 }
        throw "$Path exited with code $($process.ExitCode)."
    }
}

$setup = (Resolve-Path 'dist/OpenWispr-Setup-Intel-AMD.exe').Path
$fixture = New-Item -ItemType Directory -Path (Join-Path $env:RUNNER_TEMP 'openwispr-upgrade-test')
$oldPayload = New-Item -ItemType Directory -Path (Join-Path $fixture.FullName 'dist/OpenWispr') -Force
$installed = Join-Path $fixture.FullName 'existing install'
$legacyScript = Join-Path $fixture.FullName 'installer.iss'
$legacySource = git show v1.0.0:installer.iss
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$legacySource | Where-Object { $_ -notlike 'SetupIconFile=*' } | Set-Content -LiteralPath $legacyScript -Encoding utf8BOM
'Legacy executable fixture' | Set-Content -LiteralPath (Join-Path $oldPayload.FullName 'OpenWispr.exe')
& $env:INNO_SETUP_COMPILER $legacyScript
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$silent = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART')
Invoke-Setup (Join-Path $fixture.FullName 'Output/OpenWispr-Setup.exe') (
    $silent + ('/DIR="{0}"' -f $installed) + '/TASKS=startupicon'
) (Join-Path $fixture.FullName 'legacy.log')

$settings = New-Item -ItemType Directory -Force -Path (Join-Path $env:APPDATA 'OpenWispr')
$config = Join-Path $settings.FullName 'config.json'
'{"language":"uk"}' | Set-Content -LiteralPath $config -Encoding utf8NoBOM
$configHash = (Get-FileHash -LiteralPath $config).Hash
$startup = Join-Path ([Environment]::GetFolderPath('Startup')) 'OpenWispr.lnk'
if (!(Test-Path -LiteralPath $startup)) { throw 'The legacy setup did not create its startup shortcut.' }

Invoke-Setup $setup $silent (Join-Path $fixture.FullName 'upgrade.log')
$exe = Join-Path $installed 'OpenWispr.exe'
if ((Get-FileHash -LiteralPath $exe).Hash -ne (Get-FileHash -LiteralPath 'dist/OpenWispr-Portable-Intel-AMD.exe').Hash) {
    throw 'Setup did not replace the executable in the existing installation directory.'
}
if ((Get-FileHash -LiteralPath $config).Hash -ne $configHash) { throw 'Setup modified the existing configuration.' }
if (!(Test-Path -LiteralPath (Join-Path $installed 'msvcp140.dll'))) { throw 'Setup did not install the x64 runtime.' }
$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
if ((Test-Path -LiteralPath $startup) -or (Get-ItemPropertyValue -LiteralPath $runKey -Name OpenWispr) -ine ('"{0}"' -f $exe)) {
    throw 'Setup did not migrate the legacy startup shortcut to the updated executable.'
}
'Legacy install upgraded in place with configuration and startup preserved.'

if ([System.Runtime.Intrinsics.X86.Avx2]::IsSupported) {
    $openmp = (Resolve-Path 'dist/OpenWispr-Setup-Intel-AMD-AVX2-OpenMP.exe').Path
    Invoke-Setup $openmp $silent (Join-Path $fixture.FullName 'switch-variant.log')
    if ((Get-FileHash -LiteralPath $exe).Hash -ne (Get-FileHash -LiteralPath 'dist/OpenWispr-Portable-Intel-AMD-AVX2-OpenMP.exe').Hash) {
        throw 'Switching installer variants did not replace the installed executable.'
    }
    if (!(Test-Path -LiteralPath (Join-Path $installed 'vcomp140.dll'))) { throw 'OpenMP runtime is missing.' }
    if ((Get-FileHash -LiteralPath $config).Hash -ne $configHash) { throw 'Switching variants modified the configuration.' }
    'Switching to the OpenMP installer replaced the same installation.'
}
