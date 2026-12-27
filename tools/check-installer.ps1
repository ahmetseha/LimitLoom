# Installs for the current user, starts the app once and removes it again.
# Refuses to run if Limitloom is already installed.
param([Parameter(Mandatory)] [string] $Setup)
$ErrorActionPreference = 'Stop'
$folder = Join-Path $env:LOCALAPPDATA 'Limitloom'
$uninstall = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Limitloom'
if (Test-Path $folder) { throw "Limitloom is already installed in $folder" }

function Assert-That([bool] $Condition, [string] $Message) {
    if (-not $Condition) { throw "Failed: $Message" }
    Write-Output "ok   $Message"
}

$setupRun = Start-Process $Setup '/S' -PassThru -Wait
Assert-That ($setupRun.ExitCode -eq 0) 'setup finished'
foreach ($file in 'limitloom.exe', 'uninstall.exe') {
    Assert-That (Test-Path (Join-Path $folder $file)) "$file is installed"
}
Assert-That (Test-Path $uninstall) 'the app can be removed in the Windows settings'
# Names of imported libraries are plain text. A build computer has this one, a user may not.
$program = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes((Join-Path $folder 'limitloom.exe')))
Assert-That (-not $program.Contains('VCRUNTIME140')) 'no Visual C++ package is needed'

$app = Start-Process (Join-Path $folder 'limitloom.exe') '--autostart' -PassThru
Start-Sleep 5
Assert-That (-not $app.HasExited) 'the app stays in the tray'
Stop-Process -Id $app.Id
$app.WaitForExit()

Start-Process (Join-Path $folder 'uninstall.exe') '/S' -Wait
# The uninstaller continues in a copy of itself.
for ($i = 0; $i -lt 40 -and (Test-Path (Join-Path $folder 'limitloom.exe')); $i++) { Start-Sleep -Milliseconds 250 }
Assert-That (-not (Test-Path (Join-Path $folder 'limitloom.exe'))) 'the program files are gone'
Assert-That (-not (Test-Path $uninstall)) 'the uninstall entry is gone'
