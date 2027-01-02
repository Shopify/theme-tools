---
"theme-check-rs": minor
---

Add `Checker::mode`, which checks a theme app extension with `Mode::App`, as `.theme-check.yml`'s `context: app` does. Its checks read a file in `blocks` as an app block, and without `Checker::schemas` the checker downloads the schemas of theme app extensions. The default is still `Mode::Theme`.
