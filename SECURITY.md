# Reporting a security issue

Please [report a vulnerability privately](https://github.com/dev-tools-In/FlashShot/security/advisories/new) if a capture exposes covered pixels, a private image persists unexpectedly or you find another security problem.

Include the FlashShot version, Windows build, steps to reproduce, what happened and what you expected. Reproduce with fictional data when possible. Leave out real credentials, clipboard contents and private screenshots.

For ordinary bugs and feature requests, use [GitHub Issues](https://github.com/dev-tools-In/FlashShot/issues/new/choose).

## Checking a download

The first Windows release is unsigned. Download the executable or ZIP and `SHA256SUMS.txt` from the [same release](https://github.com/dev-tools-In/FlashShot/releases). In the download directory, run

```powershell
Get-FileHash .\FlashShot.exe -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

Compare the full hash with the line for the exact file you downloaded. For the ZIP, substitute its filename. If the values differ, do not run the download. A matching checksum checks file integrity. It does not authenticate the publisher.
