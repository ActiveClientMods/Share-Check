# Privacy

Share Check checks files on your computer. It sends nothing, asks for no account, counts no use and doesn't look for updates.

- Files are only read. The app never changes them and keeps no copies.
- Pictures of PDF pages stay in memory until another page is shown.
- The list of files is gone when you close the window.
- Of what it finds, nothing is written to the disk. The [log](logging.md) holds no file names, contents or secrets.

## What Windows sends

The window is shown by WebView2, a part of Windows made by Microsoft. WebView2 connects to Microsoft when the app starts and sends diagnostic data about itself. Microsoft calls it required, and [no app can turn it off](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/data-privacy). Optional data follows the setting "Diagnostics & feedback" of Windows.

Share Check turns off what it can:

| What | Why |
| --- | --- |
| Crash reports to Microsoft | They hold parts of the memory, so they could hold something from a file |
| SmartScreen | It sends addresses to Microsoft. The window only opens its own pages |
| Loading new parts of the browser, looking for a proxy | The window needs nothing from the network |

When WebView2 crashes, its report stays in `%LOCALAPPDATA%\io.github.activeclientmods.sharecheck\EBWebView\Crashpad`. You can delete it.

If nothing at all may be sent, check your files without a network connection. Share Check doesn't need one.
