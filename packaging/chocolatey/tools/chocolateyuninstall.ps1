$ErrorActionPreference = 'Stop'
[array]$key = Get-UninstallRegistryKey -SoftwareName 'FluidMileage*'
if ($key.Count -eq 1) {
  Uninstall-ChocolateyPackage -PackageName 'fluidmileage' -FileType 'exe' -SilentArgs '/S' -File ($key[0].UninstallString -replace '"', '')
}
