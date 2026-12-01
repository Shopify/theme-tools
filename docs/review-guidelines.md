# Review guidelines

Theme developers act on what theme tools tell them, often without a second look. These guidelines protect that trust. Use them when you write a change and when you review one.

## Principles

1. **Report only real problems.** A false positive costs more than a missed report. It teaches developers to ignore or disable the tool, and then they miss the true reports too. When a check can't be sure, it reports nothing.
2. **Stay quiet.** Every diagnostic, completion, hover and code action asks for the developer's attention. Each one has to be worth it.
3. **Good defaults, config as a last resort.** The tools work well with no configuration. An option is a sign that the default is wrong for someone, and every option adds cost for users and maintainers. The Prettier plugin follows [the same principle](./prettier-plugin-liquid/principles/opinionated.md).
4. **Upgrades are safe.** Existing checks, formatting and features keep working the same way after a minor or patch release. New checks are the exception: they ship in minor releases and can report new problems.

## Review gates

Each gate is a question about the pull request. A "no" blocks the pull request until the author fixes it, or until the reviewers accept an exception that the pull request description explains.

### Precision

- Is every report a problem the developer has to fix? Examples: a render error, a file Shopify rejects on upload, a broken editor experience, a deprecated feature.
- Does the check stay silent when it lacks information? Examples: dynamic values, files a partial checkout doesn't include, theme app extensions, missing schemas or docs.
- Do the tests and [spec cases](../specs/) cover the cases where the check stays silent, and the cases where it reports?
- Did the author run the change against a real theme, such as Dawn or Horizon, and confirm that every new report is correct?

### Signal

- Does the message say what is wrong and how to fix it, in the words a theme developer uses?
- Does the severity match the impact?
  - `error`: the theme is broken. The default `shopify theme check` run fails.
  - `warning`: a likely bug, a deprecation or a performance problem.
  - `info`: a suggestion.
- Does the change avoid reporting a problem that another check, or Shopify's own validation, already reports at the same place?
- Do completions, hovers and code actions show up only where they help?

### Defaults and configuration

- Does the feature work well with no configuration?
- If the change adds an option, does the pull request name a use case that no default can serve? Is the option documented?

### Compatibility

- Apart from a new check, does every theme that passed `shopify theme check` before this change still pass with the default fail level?
- Does existing code format the same way? A change to formatting output fixes incorrect output, and its changeset says so.
- Do check names, configuration keys, CLI flags and exported APIs keep working? A rename keeps the old name as an alias.

## New checks

A new check ships in a minor release, at any severity, including `error`. Every theme gets it on upgrade, so it can make a passing theme fail. That is why a new check meets every precision gate before it merges.
