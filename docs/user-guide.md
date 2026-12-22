# Nool Studio: how to use it

Nool Studio helps you turn a scanned Tamil book into clean text, check it, and make a PDF or Word file.
Menus are in English. To have them in Tamil, open **Settings** and change the language.

## Install
1. Open the [download page](https://github.com/mvinovivek/nool-studio/releases) and get the file ending in `setup.exe`.
2. Run it. If Windows says it protected your PC, choose **More info**, then **Run anyway**
   (only for a file you got from that page).

Your computer's light or dark setting decides how the app looks.

## The first screen
| Button | What it does |
|---|---|
| **New project** | Start on a new book |
| **Open a project folder** | Open a book whose folder you moved or copied |
| **Restore from a backup** | Get a book back from a backup zip |
| **Credits** | Whose dictionaries and tools the app uses |

Books you have opened are listed beside these, with how far each has got. Press one to carry on.
If a folder has been moved or deleted, the list says so and offers to remove the entry. No files are touched.

## Start a book
Press **New project** and choose one way:

- **Read my PDF.** The app reads the pages. This needs a Sarvam key and costs about ₹0.50 a page plus GST.
- **I already have the text.** Free. Give a Word or text file, or paste the text.
  From Google Docs use File, Download, Microsoft Word. Add the scanned PDF too if you have it:
  you can then compare with the page, and the app checks your text against its own reading.

Then give:
1. The PDF.
2. A name. A folder with this name is made.
3. How many pages make one part (5, 10, 20 or 50). You can change this later without losing work.
4. Where to keep it. The usual place is `Documents\Nool Studio`.

## The project screen
The ring shows how much of the book is checked. **Continue with part N** takes you to the first page still to do.
Below are the parts; a tick marks a finished one. At the bottom are **Make the book**, **Doubtful words**
and your Sarvam key.

## Your Sarvam key
Only needed for **Read my PDF**.
1. Open dashboard.sarvam.ai in your web browser and make an account.
2. Copy your key from the API keys section.
3. Paste it in the app and press **Save**.

The key is kept in Windows' password store, never in the book's folder or a backup. Treat it like a password.
**Change** and **Remove** are beside it. The cost is taken from your Sarvam account.

## Which program reads on your computer
Beside Sarvam, the pages are also read on your own computer, free, to find doubtful words. Choose in Settings
before pressing **Read them**; the choice is remembered. It affects only pages not read yet.

| Choice | When |
|---|---|
| **Both** (recommended, chosen at first) | Fewest words to look at. A word is trusted if either one reads it as Sarvam did. Takes a few seconds more a page |
| **Tesseract** | Nearly as few words as Both, on its own |
| **PaddleOCR** | Fastest |

## Typing in Tamil
Every box for correcting text types Tamil from English letters, by sound: `amma` gives அம்மா, `nandri` நன்றி,
`thamizh` தமிழ். A numbered list of choices opens under the box, as in Google's Tamil typing:

- **Space** or **Enter** takes the highlighted choice (the first, unless you move);
- **Up / Down** or the number keys **1-9** pick another;
- **as typed** is the exact spelling of your letters, so you can type any word, known to the app or not;
- **Esc** keeps the English letters;
- **Backspace** straight after gives the spelling as typed.

A choice you pick is offered first the next time you type the same letters. The **keyboard** button (Ctrl+Space) switches between
Tamil and English. Where two spellings are both common (`muruga`: முருக or முருகா), type `aa` for the long
vowel or pick from the list. A Tamil keyboard set up in Windows works as usual.

| Sound | Type |
|---|---|
| long vowels | `aa ee oo`, or `A I U E O` |
| ண ள ற | `N L R` (usually not needed) |
| ழ ஞ ஷ ஸ | `zh` `ny` `sh` `S` |
| ந in the middle of a word | `n-` |
| keep two letters apart | `_` (`n_g` is not ங்க) |

To correct any word, marked or not, click it. **Delete word** removes it, and **New line from here** breaks the line
before it. The pencil at the end of a line edits the whole line.

## Arrange paragraphs and verses
On the text side choose **Layout**. Each box is one paragraph (or stanza) in the finished book.
Click a line, or Shift+click for several, then:

| Button | What it does |
|---|---|
| Stanza | The chosen lines are one stanza and keep their line endings |
| Split every N | Cuts the chosen lines into stanzas of N lines |
| Paragraph | The chosen lines run together as one paragraph |
| Split line | Select one line, press it, then click the word the new line should start with (also **New line from here** when correcting a word) |
| Kind | Text, verse, commentary, heading, footnote, page header and so on |
| Join above | These lines continue the paragraph above |
| Indent | Moves verse lines in or out |
| Arrows | Moves a line up or down |
| Bin | Deletes lines |

**Ctrl+Z** undoes any of these.

### Poems that keep their lines
Lines of a **Paragraph** run together in the finished book. Lines of a **Stanza** keep their line endings,
with a gap before the next stanza.

- **One stanza, any length:** click its first line, Shift+click its last, press **Stanza**.
- **Find stanzas:** select all the verse lines and press it. It splits after verse numbers such as (க) or 12;
  where there are none, at the wider gaps on the page. Verses of different lengths come out each at its own.
  Check the boxes afterwards; Ctrl+Z undoes it.
- **Equal lengths:** select a run of lines, choose a number beside **Split every** (4 for Naaladiyar, 3 for
  three-line verses) and press it. Choose a different number for the next chapter.

## Settings
The gear button (and **Settings** on the first screen) sets the language of menus (English at first, or Tamil), Tamil
typing, the reader on this computer and the Sarvam key.

## Check a part
The scanned page is on the left and its text on the right. The green box on the page shows the line you are on.

1. If the pages are not read yet, press **Read them**. The cost is shown on the button first.
   You may **Stop** at any time; what is read is kept and not charged again.
2. Press **F8**, or **Next doubtful word**.
3. Compare with the page, then:
   - **It is right** keeps the word;
   - a suggestion with an arrow replaces it;
   - or type the right word and press **Change**;
   - **Right everywhere** accepts this spelling in the whole book.
4. Press **Mark this page checked**. If doubtful words remain, the app asks once more.

### What the colours mean
| Colour | Meaning |
|---|---|
| Red | Most likely wrong |
| Orange | Worth a careful look |
| Yellow | Probably right; the two readings differ |

**Words without colour can still be wrong.** Read the page through if it matters.

### Change a whole line
Press the pencil at the right of the line. You can:
- retype the line (saving an empty line removes it);
- say what kind of line it is (verse, commentary, heading, footnote, page header and so on);
- add a line that was missed, below this one.

The kind of line decides how it looks in the finished book. Page headers and page numbers are left out.

### Keys
| Key | Does |
|---|---|
| F8 | Next doubtful word |
| Ctrl+Z | Undo the last change on this page |
| Escape | Close the box |
| Left, Right (or Page Up, Page Down) | Previous and next page of the part |

## Finish the book
**Doubtful words** lists repeated doubts together. **Right everywhere** accepts one; **Change all** replaces it
after asking you. Change all only if you are sure: each changed page can be undone, but one page at a time.

**Make the book** writes into the project's `exports` folder:
- **PDF**, on A5 (book) or A4 (large print);
- **Word**, to keep editing;
- **Plain text**.

A file made before every page is checked says it is a draft. Earlier exports are never replaced.
**Show folder** opens the project's folder with the file just made selected.

## Keep your work safe
Work is saved as you go. Also:
- Press **Back up this project** now and then and keep the zip on another drive or a pen drive.
  The app reminds you after 10 newly checked pages.
- To get it back: **Restore from a backup** on the first screen. It never replaces an existing folder.
- Do not edit the files inside the project folder by hand.

## When something goes wrong
| Message or problem | What to do |
|---|---|
| Sarvam did not accept the key | Press **Change** and paste the key again |
| Sarvam says the account has no credit left | Add credit on the Sarvam website |
| Sarvam is busy, or the internet failed | Press **Read them** again later; a page already sent is not charged twice |
| book.pdf in this folder has been changed | Restore the project from a backup |
| The project file was damaged | Nothing: the last good copy has been restored |
| Your own text was not found for a page | The app shows its own weaker reading; check that page fully |
