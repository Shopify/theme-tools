---
"theme-check-rs": minor
---

Add `Checker::run_files`, which checks only the files that it names, such as the files being edited. The run still reads every file of the theme, so the checks that look at other files, like the locales, the snippets that a file renders and the theme graph, still find them. Each named file gets the same offenses as in a full run, in the same order.
