$ErrorActionPreference = 'Stop'

$packageName = 'aegispq'
$toolsDir = Split-Path -Parent $MyInvocation.MyCommand.Definition
$version = '0.1.0'

$url64 = 'https://github.com/RohitNale/aegispq/releases/download/v0.1.0/aegispq-0.1.0-x86_64-setup.exe'
$checksum64 = '63108a88eec72f7d78a649fd38a1f74a1d4d71cedb03fca480b52120f1066c1a'
$urlArm64 = 'https://github.com/RohitNale/aegispq/releases/download/v0.1.0/aegispq-0.1.0-arm64-setup.exe'
$checksumArm64 = '6801cb324366490bf9c52521c77a4b715ffa8583607c038a249539d99fddb426'

$isArm64 = ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') -or ($env:PROCESSOR_ARCHITEW6432 -eq 'ARM64')
if ($isArm64) {
  $url = $urlArm64
  $checksum = $checksumArm64
} else {
  $url = $url64
  $checksum = $checksum64
}

$packageArgs = @{
  packageName    = $packageName
  fileType       = 'exe'
  url            = $url
  checksum       = $checksum
  checksumType   = 'sha256'
  silentArgs     = '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP-'
  validExitCodes = @(0)
}

Install-ChocolateyPackage @packageArgs
