<div align="center">

<img src="assets/logo.svg" width="88" height="88" alt="">

# Share Check

**See what a file would reveal before you send it.**

[![Windows 11](https://img.shields.io/badge/Windows-11-6E7781)](docs/install.md)
[![Files stay on your computer](https://img.shields.io/badge/files-stay%20on%20your%20computer-17808F)](docs/privacy.md)
[![English and German](https://img.shields.io/badge/UI-English%20%C2%B7%20Deutsch-6E7781)](docs/usage.md#language)
[![MIT license](https://img.shields.io/badge/license-MIT-17808F)](LICENSE)

[Install](docs/install.md) · [Using it](docs/usage.md) · [Privacy](docs/privacy.md) · [Logging](docs/logging.md) · [Development](docs/development.md) · [Releases](docs/releases.md)

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/window-dark.png">
  <img alt="Share Check with six files. An invoice is selected. The list shows the name, address and bank account under its black bars, and the page next to it has a frame around each of them." src="docs/images/window-light.png">
</picture>

A black bar in a PDF often only lies on top of the text. A Word file remembers what was deleted, and a photo knows where it was taken. Share Check shows such things and their exact place, so they can be removed before the file is sent.

[Installing Share Check](docs/install.md) says how to get it.

## What it finds

- <img src="docs/images/icons/file-text.svg" width="18" height="18" align="absmiddle" alt=""> **PDF:** text under bars and other shapes, text only marked for removal, hidden layers, comments, attached files, author and other properties
- <img src="docs/images/icons/file-pen-line.svg" width="18" height="18" align="absmiddle" alt=""> **Word:** tracked changes, hidden text, comments, author and other properties
- <img src="docs/images/icons/file-spreadsheet.svg" width="18" height="18" align="absmiddle" alt=""> **Excel:** hidden sheets, rows and columns, comments and notes, links to other files, author and other properties
- <img src="docs/images/icons/presentation.svg" width="18" height="18" align="absmiddle" alt=""> **PowerPoint:** hidden slides, hidden objects and objects beside a slide, speaker notes, comments, links to other files, author and other properties
- <img src="docs/images/icons/camera.svg" width="18" height="18" align="absmiddle" alt=""> **Photos** (JPEG, PNG, HEIC and AVIF): the place, the serial number and owner of the camera, date and other properties, also of photos inside a PDF or Office file
- <img src="docs/images/icons/key-round.svg" width="18" height="18" align="absmiddle" alt=""> **Logs, texts and recorded web requests** (HAR): passwords, tokens, cookies and private keys, and if wanted also email addresses, phone numbers and IBANs

[Using Share Check](docs/usage.md) has the full list.

## How it works

- <img src="docs/images/icons/mouse-pointer-click.svg" width="18" height="18" align="absmiddle" alt=""> **Three ways in:** drop files on the window, choose them, or right-click them in Explorer
- <img src="docs/images/icons/scan-text.svg" width="18" height="18" align="absmiddle" alt=""> **The exact place:** the page, paragraph, cell or line of each finding. PDF pages are shown with a frame around what was found
- <img src="docs/images/icons/eye-off.svg" width="18" height="18" align="absmiddle" alt=""> **Secrets stay masked** until you choose to see one. The result can be copied as text, and there they are always masked
- <img src="docs/images/icons/keyboard.svg" width="18" height="18" align="absmiddle" alt=""> **Works with the keyboard,** in light and dark mode
- <img src="docs/images/icons/languages.svg" width="18" height="18" align="absmiddle" alt=""> **English and German,** as Windows is or as you choose

## What it does with your files

- <img src="docs/images/icons/lock.svg" width="18" height="18" align="absmiddle" alt=""> It only reads them, and never changes them. Findings are removed in the program that made the file.
- <img src="docs/images/icons/wifi-off.svg" width="18" height="18" align="absmiddle" alt=""> They stay on your computer. Share Check sends nothing and works without a network. [Privacy](docs/privacy.md) says what Windows itself sends.
- <img src="docs/images/icons/scroll-text.svg" width="18" height="18" align="absmiddle" alt=""> The [log](docs/logging.md) holds no file names, nothing from your files and no secrets.

## What it can't do

Share Check never says that a file is safe. It says what it checked, what it found and what it could not check. For example, it can't read text in pictures and scans, and it can't find a password in the middle of a sentence. It can also report something that is harmless, most often in program code.

It doesn't check old Office files (`.doc`, `.xls`, `.ppt`) or files with a password.

## License

[MIT](LICENSE). The icons are from [Lucide](https://lucide.dev) ([ISC](https://lucide.dev/license)).
