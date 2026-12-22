# Credits

Nool Studio's checks exist because these people shared their work. Thank you.
The same list is inside the app, under **Credits** on the first screen.

## Words and dictionaries
| Source | Who | Terms |
|---|---|---|
| Tamil word frequencies, [all_tamil_words](https://github.com/KaniyamFoundation/all_tamil_words) | Kaniyam Foundation (கணியம் அறக்கட்டளை, kaniyam.com) and its contributors | "Public Domain" (the repository's README) |
| சொற்குவை (Sorkuvai) words, [sorkuvai.tn.gov.in](https://sorkuvai.tn.gov.in/) | செந்தமிழ்ச் சொற்பிறப்பியல் அகரமுதலித் திட்ட இயக்ககம் (Directorate of the Tamil Etymological Dictionary Project), Government of Tamil Nadu. Site designed and maintained by the Karky Research Foundation (கார்க்கி ஆராய்ச்சி நிறுவனம்) | [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) ([statement](https://sorkuvai.tn.gov.in/disclaimer/index.html), read 2026-12-22) |
| *A Comprehensive Tamil and English Dictionary of High and Low Tamil*, 1862 | Miron Winslow. Digitised by the [Digital Dictionaries of South Asia](https://dsal.uchicago.edu/dictionaries/winslow/), University of Chicago | The book is out of copyright; the site states no terms of its own |
| [Tamil-corpus](https://github.com/neechalkaran/Tamil-corpus), where the Winslow and Sorkuvai files were gathered from | Neechalkaran (நீச்சல்காரன்) | The repository states no licence for these files; the terms above are those of the sources |

### The shipped word list
`words.tsv.gz` combines the three lists above: the Tamil words in them, with Kaniyam's counts. It is changed from the
originals in that way. Because it contains Sorkuvai words, the list is offered under CC BY-SA 4.0.
This applies to the word list, not to the app's code.

## Grammar, reading and typesetting
| What | Who | Licence |
|---|---|---|
| [ThamizhiMorph](https://github.com/sarves/thamizhi-morph), recognises inflected words | K. Sarveswaran and colleagues (Sarveswaran, Dias, Butt, 2019) | Apache-2.0 |
| PaddleOCR and the PP-OCRv5 Tamil model, reads pages on the computer | PaddlePaddle authors | Apache-2.0 |
| [Tesseract](https://github.com/tesseract-ocr/tesseract) and its Tamil and English data, reads pages on the computer | Tesseract authors | Apache-2.0 |
| Leptonica and the other libraries Tesseract uses | their authors | BSD-2 (Leptonica); the others under their own licences |
| Typst, makes the PDF | Typst project | Apache-2.0 |
| PDFium, shows pages | PDFium authors | see the licence file shipped with the app |
| ONNX Runtime and DirectML | Microsoft | MIT; Microsoft's redistribution terms |
| Noto Tamil fonts | Google and the Noto project | OFL-1.1 |
| Plus Jakarta Sans | Tokotype | OFL-1.1 |
| Phosphor Icons | Phosphor Icons | MIT |
| Tauri and Svelte, the app's frame and screens | their communities | MIT or Apache-2.0 |

Reading with a key uses the Sarvam Document AI service, under the person's own Sarvam account.
