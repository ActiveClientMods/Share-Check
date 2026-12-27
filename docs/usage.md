# Using Share Check

Share Check shows what is still in a file although nobody sees it, and finds passwords and other secrets in logs. It only reads files, on your computer, and never changes them. [Privacy](privacy.md) says what leaves your computer. At the moment it checks PDF, Word, Excel and PowerPoint files, photos (JPEG, PNG, HEIC and AVIF), logs and other texts, and recorded web requests (HAR).

## What it finds

| In | What |
| --- | --- |
| PDF | Text under bars, other shapes and images, and text that is only marked for removal |
| | Text and images on layers that are switched off, and the names of the layers |
| | Comments and who wrote them |
| | Attached files |
| | Properties, such as author, company, program and dates |
| Word | Tracked changes: deleted, added and moved text, and who did it |
| | Hidden text |
| | Comments and who wrote them |
| | Properties, such as author, company, template and editing time |
| Excel | Hidden sheets, also those that Excel doesn't list as hidden |
| | Hidden rows and columns with something in them |
| | Comments and notes, and who wrote them |
| | Links to other files |
| | Properties, such as author, company and the folder it was saved in |
| PowerPoint | Hidden slides |
| | Hidden objects, and objects beside a slide |
| | Speaker notes |
| | Comments and who wrote them |
| | Links to other files |
| | Properties, such as author and company |
| Photos | The place where it was taken |
| | Serial numbers and owner of the camera |
| | Other properties, such as camera, date, author and program |
| Photos and files inside a PDF or Office file | The same, for example the place in a photo or a hidden sheet in a workbook |
| Logs and other texts | Passwords, also in addresses such as `https://user:password@example.com` |
| | Tokens and keys for services, such as GitHub, Slack, Stripe and AWS |
| | Authorization headers and cookies |
| | Private keys |
| | Email addresses, phone numbers and account numbers (IBAN), if "Personal data in logs" is switched on |
| Recorded web requests | The same, in the addresses, headers and contents of requests and answers |

## Add files

- Drop them on the window, or
- press "Choose files", or
- right-click them in Explorer, choose "Show more options" and then "Check with Share Check".

Each file is checked at once. The list on the left shows how far it is and how many findings it has.

## Read the result

Select a file to see its findings, in groups with the same problem. Each group says what to do about it. Each finding shows the text and its place. Findings with a blue sign are in most files and rarely matter, such as the program that made the file.

In a Word file the place is a paragraph, with the heading above it and how it starts. Word files hold no page numbers, as Word only works them out when it shows them.

In a log the place is a line and a column. In recorded web requests it is the number of the request, its address and the part that has the secret.

In an Excel file the place is a sheet and its cells. Numbers are shown as they are in the file, so a date can be a number such as 46383.

In a PowerPoint file the place is a slide with its title. For an object it is also the name that the Selection Pane of PowerPoint shows. A title beside its slide is not reported, as PowerPoint puts it there for screen readers.

Photos and files inside a file are checked like others. The place then also says in which one it is, such as "In image1.jpeg, Slide 3". Only what has a red or yellow sign is shown of them, and nothing that the outer file tells too. A chart brings a small table with its numbers, which has a blue sign. Files of other kinds inside, such as videos, are not checked, and the result says so.

In a PDF, the page is next to its findings, as the receiver would see it. There is a frame around each thing that was found on it. Press the place of a finding, such as "Page 2", and the page shows it. Press a frame, and the list shows the finding. The arrows above the page go to the other pages, and the magnifier makes it larger. In a small window, "Show page" opens the page and "Findings" leads back.

Above the findings you see what was checked and what was not. "Nothing found" only speaks for what was checked. It doesn't say that the file is safe.

## Secrets

Passwords, tokens and other secrets are masked, so nobody next to you can read them. Of long ones you see the first four letters. Press the eye to show a secret, and once more to hide it. Shown secrets are masked again when you go to another file.

A secret that is in a file many times is one finding. "Further places" opens the other places. The first 20 are listed, and the rest are counted.

Secrets are found by how they look, or by a name in front of them, such as `password=` or `Cookie:`. A password in the middle of a sentence can't be told from other words. Texts such as `password=***` don't count. What looks less certain has a yellow or blue sign.

Logs can be of any size. Names, addresses and other data about people are not searched for, and the result says so.

## Personal data in logs

"Personal data in logs" at the lower edge of the window also searches logs, other texts and recorded web requests for email addresses, phone numbers and account numbers. It is off at first, as many logs are full of email addresses, and not everything that looks like such data is one. The choice is kept, and logs in the list are checked again when it changes.

| What | How it is found |
| --- | --- |
| Email addresses | By how they look. Accounts of programs such as `git@` and `noreply@` don't count, and neither do logins to servers |
| Phone numbers | With a plus and the code of the country, or with a name in front of them such as `phone=` or `Telefon:` |
| Account numbers | In the international format (IBAN), when the check digits are right |

A phone number without a plus and without a name in front of it can't be told from other numbers. In the pages and programs of recorded web requests only secrets are searched for, as they are full of the addresses of their authors.

## Copy the result

The button with two sheets next to the name of the file copies its result as text, for example for a message or a note. "Copy result" in the menu of the right mouse button does the same. The text has the name of the file, what was checked and what was not, and all findings with their places. Secrets stay masked, also while the window shows them. All other findings are written out, so look at the text before you send it.

## Check a file again

When you changed a file, press "Check again". Share Check reads it from the disk once more. F5 does this for all files.

## Take a file off the list

Press the cross next to its name, or the Delete key. Share Check only forgets the file. It stays on your disk.

A right click on a file has all of this in a menu. "Remove all from list" is there too. To copy a text that was found, select it and use the same menu, or press Ctrl+C.

## Keys

| Key | What it does |
| --- | --- |
| Up, Down, Home, End | Move through the list |
| Delete | Takes the selected file off the list |
| F5 | Checks all files again |
| Shift+F10 or the menu key | Opens the menu of the selected file |
| Tab, then Enter or Space | Reaches and uses everything else |

## Language

The window is in English or German, as Windows is. "Language" at the lower left changes that at once, and Share Check remembers it. The entry in the Explorer menu keeps the language that was chosen when Share Check was installed.

## When something goes wrong

A file that can't be checked says why and what you can do. "Open log" at the lower edge opens a file with what happened, see [Logging](logging.md). It holds no names and nothing from your files, so you can send it with a question.
