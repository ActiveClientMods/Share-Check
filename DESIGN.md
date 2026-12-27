# Design

Share Check looks like an inspection sheet: quiet paper, clear lines, one ink. People open it for a moment before they send something. They should see at once whether something was found, where it is, and what was not checked.

The values are in `src/styles/tokens.css`. Components use only these tokens and never their own numbers. A new value needs a token first, and a token needs a use.

## Principles

1. **The findings come first.** On the empty window, "Choose files" is the strongest thing. Once there are results, the findings are.
2. **Never promise safety.** Without findings the window says "Nothing found in what was checked", in plain text. It is not green and has no check mark in a shield.
3. **What was not checked is always visible.** It is as easy to find as what was found.
4. **Lines before boxes.** Space and thin lines separate things. A box is only there when it groups something, and never lies in another box.
5. **One ink.** Petrol marks what can be done and what is chosen. Nothing else uses it.

## Logo

A page with a folded corner. Two lines cut it into an S, for Share. The lines stand for the lines of text that someone covered.

- It has two flat colours, `#17808f` and `#8fd3dc`. They work on light and dark, so there is only one version. There is no gradient, shadow or tile behind it.
- `scripts/icon.ts` draws it. Each size of the app icon is drawn on its own with edges on whole pixels, so it stays sharp at 16 pixels.
- It is on the program, the window, the installer, the entry in the Explorer menu, the empty window and the README. Once there are files, the window doesn't show it, as the findings come first.
- The installer shows it on `--side` of the light mode, beside its first and last page. `scripts/icon.ts` draws this picture too.
- Leave free space around it of at least the thickness of the S.

## Colours

Each colour is a pair in OKLCH, written once with `light-dark()`. The window follows Windows. The greys lean a little towards the petrol, so both belong together.

| Role | Token | Used for |
| --- | --- | --- |
| Background | `--paper` | The main part of the window |
| | `--side` | The list of files |
| | `--raised` | Things that float |
| | `--hover`, `--selected` | Rows under the pointer, and the chosen one |
| Lines | `--rule` | Between rows and parts |
| | `--control-rule` | The edge of buttons and fields |
| Text | `--text` | Headings, findings |
| | `--text-muted` | Places, explanations, labels |
| Action | `--action`, `--action-hover`, `--on-action` | The main button, links, focus, the chosen row |
| Danger | `--danger` | Someone meant to hide this, and it is still there |
| Warning | `--warning` | It may be there by accident, or a file could not be checked |
| Info | `--info` | Most files have it, and it rarely matters. Also what was not checked |

There is no colour for success. It would say that a file is safe, which the app can't know.

Danger, warning and info always come with an icon and a word, so nobody needs to tell colours apart. Text has a contrast of at least 4.5 to 1 on every surface, the edge of a control 3 to 1. A unit test checks each pair in both modes.

## Type

Segoe UI Variable, the font of Windows 11. Cascadia Mono only for text that comes from a file, so it is never taken for a text of the app.

| Token | Size and line | Used for |
| --- | --- | --- |
| `--type-title` | 22 / 28 px | The name of the file, the title of the empty window |
| `--type-heading` | 16 / 22 px | Groups of findings |
| `--type-body` | 14 / 20 px | Everything else |
| `--type-control` | 14 / 20 px, bold | Buttons, names in the list |
| `--type-file` | 13 / 20 px | Text from a file |
| `--type-small` | 12 / 16 px | Labels |

Sizes are in `rem`, so they follow the text size of the user.

## Space and shape

- Distances are multiples of 4 px, from `--space-1` to `--space-12`. The space between groups is at least twice the space inside one.
- Corners have 8 px. An inner corner is the outer one minus the distance between them, but at least 4 px.
- Only things that float have a shadow.

## Layout

The files are on the left with their state, the selected file is on the right. Its facts are on top, with what was checked and what was not, so nobody has to scroll past the findings for them. Then come the findings in groups. In a narrow window the list moves above the file.

A file with pages shows them next to its findings. Each finding has a frame on the page, in the colour of its severity. The frame has light edges, so it can be seen on white paper and on a black bar. Choosing a finding in the list or on the page makes it stand out in both. The paper stays white in dark mode, as that is what the receiver sees. Without room for both, the page takes the place of the findings, and a button leads back.

The lower edge has what is needed now and then: the language and the log. There is no page for settings, as one setting doesn't need it.

A secret is masked, with an eye at the end of its line that shows it. Each one is shown on its own, so a glance over the shoulder never sees them all.

## Mouse and menus

The pointer is a hand over everything that can be clicked, and an arrow over everything else. Only what is shown about a file can be selected and copied.

The browser that shows the window has a menu and keys of its own, such as "Refresh". They belong to web pages, so the window replaces them. A right click opens a menu with what can be done here. Everything in it can be done without it too, and its keys are shown. Taking a file off the list says "from list", so nobody thinks the file is deleted.

## Motion

Motion shows where something came from. It takes 120, 180 or 240 ms with `cubic-bezier(0.4, 0, 0.2, 1)`, changes only `transform` and `opacity`, can be interrupted and never makes anyone wait. With reduced motion it takes no time.

## Keyboard and screen readers

Everything works with the keyboard. The focus is a 2 px petrol line with a gap of 2 px. New results are announced once and not one by one.

## Words

Short and plain, in English and German. A message about a problem says what happened and what to do next.
