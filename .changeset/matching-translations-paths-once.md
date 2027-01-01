---
"theme-check-rs": patch
---

`MatchingTranslations` is faster on themes with many locale files. It finds the keys of the default locale once for each run, not once for each locale file, and it finds the closest key of a missing translation only when a translation is missing. It reports the same offenses.
