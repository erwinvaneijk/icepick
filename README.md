#Icepick is a reimplementation of Selecta in Rust

![Build Status](https://github.com/erwinvaneijk/icepick/actions/workflows/build.yml/badge.svg)

A fuzzy text selector for files and anything else you need to select.
Use it from vim, from the command line, or anywhere you can run a shell command.

## Installation

Requires Rust 1.85 or newer. In this repository, rustup uses the version in `rust-toolchain.toml`.

Clone the repo and then run:

```
cargo build --release
```

and put the resulting `target/release/icepick` executable on your `PATH`.

Then you can pipe input to it and fuzzy select on it:

```
find . -name "*.css" | icepick | xargs rm
```

Type to search, and use the cursor keys or `^P` and `^N` to walk through the list, which scrolls along.
Page Up and Page Down, or `^B` and `^F`, move a whole page. Enter picks the selected line, `^C` stops without picking one.
When you change the search, the first line is selected again.

The above commend would allow you to match on all CSS files in your current
directory and remove the selected one.

For more uses see [the original Ruby implementation](https://github.com/garybernhardt/selecta) by Gary Bernhardt.

## Themes

`icepick --theme something` takes its colors from `~/.config/icepick/themes/something.yml`,
or from `$XDG_CONFIG_HOME/icepick/themes/` if that variable is set. The [themes](themes/)
directory has 37 themes, converted from those of [vivid](https://github.com/sharkdp/vivid). Each has the full
palette of the original, so you can easily pick other colors for an item. To install them all and try one:

```
mkdir -p ~/.config/icepick/themes
cp themes/*.yml ~/.config/icepick/themes/
find . -name "*.css" | icepick --theme molokai
```

To always use a theme, name it in `~/.config/icepick/config.yml`. The `--theme` option overrides this.

```yaml
theme: molokai
```

The theme format is similar to that of vivid. First name your colors, then use them:

```yaml
colors:
  pink: 'f92672'

matched:
  foreground: pink
  font-style: bold underline
```

* Items: `topline` (the query), `matched` (the matching part of a line), `text` (the rest of that line)
  and `selected` (the current line). An item you leave out keeps its default style.
* Properties: `foreground`, `background` and `font-style`.
* Colors: a name from `colors`, `'RRGGBB'` in quotes, or a color of your terminal: `black`, `red`, `green`,
  `yellow`, `blue`, `magenta`, `cyan` or `white`, or one of these with `bright_` in front. `RRGGBB` needs a terminal with true color support.
* Font styles: `regular`, `bold`, `faint`, `italic`, `underline` and `reverse`.

## Contributing

* Fork it
* Add a test
* Make it pass
* Open a pull request

All kinds of fixes and improvements are welcome, from improvements in the algorithm to more idomatic rust or documentation improvement.
Even adding an issue for something that is broken is awesome!

If you have an idea to improve performance, run `make bench` (needs the nightly toolchain) and see how the results compare.

## Contributors:

@felipesere
@heruku
@carols10cents
@erwinvaneijk

