$ErrorActionPreference = 'Stop'

$packageName = 'aegispq'
$innoAppId = '{8F3B6D4E-4B1C-4E9A-9D7A-3C2B5E6F7A8B}_is1'
$uninstallKeys = @(
  'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall',
  'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall',
  'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall'
)
$removed = $false

foreach ($key in $uninstallKeys) {
  Get-ChildItem -Path $key -ErrorAction SilentlyContinue | ForEach-Object {
    $props = Get-ItemProperty -Path $_.PSPath -ErrorAction SilentlyContinue
    if (-not $props) { return }
    if (($_.PSChildName -ne $innoAppId) -and ($props.DisplayName -notlike 'AegisPQ*')) { return }
    $uninstaller = $null
    if ($props.UninstallString) {
      $uninstallString = $props.UninstallString.Trim()
      if ($uninstallString -match '^"([^"]+)"') {
        $candidate = $Matches[1]
      } else {
        $candidate = ($uninstallString -split '\s+', 2)[0]
      }
      if (Test-Path -LiteralPath $candidate) { $uninstaller = $candidate }
    }
    if (-not $uninstaller -and $props.InstallLocation) {
      $candidate = Join-Path $props.InstallLocation 'unins000.exe'
      if (Test-Path -LiteralPath $candidate) { $uninstaller = $candidate }
    }
    if (-not $uninstaller) { return }
    Uninstall-ChocolateyPackage -PackageName $packageName -FileType 'exe' `
      -SilentArgs '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP-' -File $uninstaller -ValidExitCodes @(0, 1605, 1614, 1641, 3010)
    $removed = $true
  }
}

if (-not $removed) {
  Write-Warning "AegisPQ (0.1.0) was not found in the uninstall registry. Nothing to remove."
}
