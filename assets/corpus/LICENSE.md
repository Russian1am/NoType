# OctoType training data

## Word lists and part-of-speech annotations

The two lists in source/, the derived VTC1 files in compiled/ and the tagged
lists in full/*.pos are distributed under
[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).

The initial words are from the original OctoType starter lists (fallback/,
[CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/)).
Additional words and all words used in the tagged lists come from Hermit Dave,
[FrequencyWords](https://github.com/hermitdave/FrequencyWords/tree/525f9b560de45753a5ea01069454e72e9aa541c6/content/2018),
2018 Russian and English 50k lists, derived from
[OPUS OpenSubtitles2018](https://opus.nlpl.eu/OpenSubtitles2018.php),
courtesy of [OpenSubtitles](https://www.opensubtitles.org/).

OctoType removes counts and duplicates, filters words by script, length,
vocabulary and spelling, merges the starter words and builds a VTC1 index.
The first 12,000 entries per language retain their 0.3.0 order. Another
13,000 entries per language were selected from the 50k lists. For full/*.pos
OctoType selects and groups words by part of speech. Some can have more than
one grammatical function. Retain the attribution and license when redistributing
the lists and derivatives.

## Full text sentence packs

Sentences in full/*.sentences and full/*.numbers are by
[Tatoeba.org](https://tatoeba.org/) contributors. Source packs were curated
by darakuneko for [Pipette](https://github.com/darakuneko/pipette-typing-data/tree/3d932a69e9928e3af1988a0014e95e8898ab4d4f).
Only the **english** and **russian** packs designated
[CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) in that
[snapshot](https://github.com/darakuneko/pipette-typing-data/blob/3d932a69e9928e3af1988a0014e95e8898ab4d4f/README.md#licensing--attribution)
were used. OctoType selected 58 English and 76 Russian sentences verbatim and
separated those containing digits. Case and punctuation can be changed during
practice. CC0 applies to the sentence data independently of the word lists.
