<h1 align="center">Filewalker</h1>

![image](./img/demo.png)

<h2 align="center">A TUI file browser that fits fits nicely into your IDE's terminal!

<p align="center">
  <br>
  <a href="#overview">Overview</a> •
  <a href="#features">Features</a> •
  <a href="#planned-features">Planned features</a> •
  <a href="#installation">Installation</a> •
  <a href="#configuration">Configuration</a> •
  <a href="#reporting-issues">Reporting issues</a> •
  <a href="#credits">Credits</a>
</p>

## Overview

> [!WARNING]
> This project has may or may not get maintained further,
> install at your own risk!

Placeholder

## Features

### Tested terminals

- Ptyxis
- GNOME terminal
- Konsole
- Kitty
- Visual Studio Code terminal (With appropriate font)
- Zed terminal
- Kate terminal

If you use this in another terminal and it works, open an issue and I will add it to the list.

## Planned features

- [ ] Command line arguments
- [ ] Theming
- [ ] Clear display of errors at runtime

## Installation

This program depends heavily on `xdg-open` for opening files,
I do not know what happens when you don't have it.

If you do not have Rust installed, follow the installation guide [here](https://doc.rust-lang.org/book/ch01-01-installation.html).

> [!CAUTION]
> This program is built for Linux systems, do not expect it
> to compile or run well on any other systems

### Building from source

```bash
# Clone the repository
# run this command in a directory of your choosing
git clone https://github.com/Hi-1mYara/filewalker
cd filewalker/

# (RECOMMENDED)
# This wil automatically make it available, 
# as ~/.cargo/bin should be included in $PATH
cargo install --path .

# OR
# Build the project
# the executable will be found in target/release/filewalker
cargo build --release
```

If you wish to execute the program from the command line by its name alone, include it in `$PATH`

## Configuration

The settings file, which is found at `$HOME/.config/filewalker/settings.toml`, is a toml file with the following options:

> [!NOTE]
> A wiki on GitHub is planned, but it is not guaranteed.

```toml
[filesystem]
forbidden_paths = ["/dev"]
show_hidden_files = false
obey_ignore = false

[other]
is_stupid_setting = true
```

## Reporting issues

When you see a problem in the code, run into bugs or the README/license is wrong, please open an issue.
Include in your report the steps to reproduce the errors and your operating system.
If you think there is something else about the configuration of your system that may be causing the problem, include that too.  

### Reporting guidelines

- Be civil and respectful.
- Keep it to the problem at hand.
  - Only comment on technical details.
  - Keep any personal details out of the issue, for both your privacy and for reducing clutter in your report.

## Credits

- Hi_1mYara (as in, me)
