# Installing Share Check

Share Check needs Windows 11, on a computer with an Intel or AMD processor.

1. Download `ShareCheck-<version>-setup.exe` from the [releases](https://github.com/ActiveClientMods/Share-Check/releases).
2. Open it. It installs the app for your user and needs no administrator.

The app is in the start menu then. In Explorer, right-click a file, choose "Show more options" and then "Check with Share Check".

## When Windows warns

The app isn't signed, so Windows doesn't know who made it. When you open the installer, Windows can say "Windows protected your PC". [Check the download](#check-the-download) first. Then choose "More info" and "Run anyway".

Smart App Control and the rules of some companies block apps that aren't signed. Then Share Check can't be installed on this computer.

## Check the download

Both ways show whether the file was changed. The second one also proves that GitHub built it from the code in this repository.

**With the checksum:** the release has a file `SHA256SUMS`. Compare it with what PowerShell prints:

```powershell
(Get-FileHash ShareCheck-<version>-setup.exe).Hash.ToLower()
```

**With the proof of origin:** this needs the [GitHub CLI](https://cli.github.com).

```powershell
gh attestation verify ShareCheck-<version>-setup.exe --repo ActiveClientMods/Share-Check
```

## Update

Share Check never looks for updates, as it doesn't use the network. Watch the releases on GitHub to hear about them: choose "Watch", "Custom" and "Releases". Install a new version over the old one.

## Uninstall

Open the settings of Windows, choose "Apps", "Installed apps" and "Share Check", and uninstall it. The log and the chosen language stay in `%LOCALAPPDATA%\io.github.activeclientmods.sharecheck` unless you choose to delete the data of the app.

## What is installed

The app is in `%LOCALAPPDATA%\Share Check`. The file `licenses.txt` there has the licences of all libraries in it.
