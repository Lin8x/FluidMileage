$ErrorActionPreference = 'Stop'
$packageArgs = @{
  packageName    = 'fluidmileage'
  fileType       = 'exe'
  url64bit       = 'https://github.com/Lin8x/FluidMileage/releases/download/v@VERSION@/FluidMileage-windows-x64-setup.exe'
  checksum64     = '@SHA256:FluidMileage-windows-x64-setup.exe@'
  checksumType64 = 'sha256'
  silentArgs     = '/S'
  validExitCodes = @(0)
}
Install-ChocolateyPackage @packageArgs
