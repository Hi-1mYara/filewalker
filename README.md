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
  <a href="#license">License</a>
</p>

[![Cooked Up With Ratatui!](https://img.shields.io/badge/Cooked_up_with_Ratatui!-000?logo=ratatui&logoColor=fff)](https://ratatui.rs/)
[![Hope This Doesn't Rust Away...](https://img.shields.io/badge/Hope_this_doesn't_Rust_away...-f75400?logo=rust&logoColor=fff)](https://rust-lang.org/)

<!-- <p align="center">
    <a href="https://rust-lang.org/">
      <img alt="[Rust] It's pretty quick!" src="https://img.shields.io/badge/It%27s_pretty_quick!-black?logo=rust&logoColor=white">
    </a>
</p> -->

## Overview

> [!WARNING]
> This project has may or may not get maintained further,
> install at your own risk!

Ever needed a little file browser while working on a project, but don't want to have a whole other window outside of your IDE?

No? Okay... Well anyway. I did! So I made Filewalker, a file browser that fits well within the small terminal window of your IDE.

Need to quickly find the modification/creation date, full name, or size of a file outside of your project? Use the metadata tab on the right.
Files also have icons, so no need to individually look at each file to figure it out.
Lost a file somewhere in a directory but don't want to bother opening a file searcher? Just open the search screen and dial in the location and search depth, it shows the complete path in a nice and ordered list.
You can even open files, which will open it in the default application configured on your system!

It has been tested with a few IDEs (like Visual Studio Code, Zed, Arduino IDE V2), but it also just works in your normal terminal like Konsole.

## Features

- **Browse:** Move between directories, go back to your HOME directory, look to your heart's content.
- **Search:** Search for files or directories, specify where to search, how many directories deep, and whether or not to show hidden files,
- **Open:** Open files in the default application for the filetype using `xdg-open`.

### Tested terminals

- Visual Studio Code terminal (with appropriate font)
- Arduino IDE V2 (icons missing)
- Zed terminal
- Kate terminal
- Ptyxis
- GNOME terminal
- Konsole
- Kitty

If you use this in another terminal and it works, open an issue and I will add it to the list.

## Planned features

- [ ] Command line arguments
- [ ] Theming
- [ ] Clear display of errors at runtime

## Installation

> [!CAUTION]
> This program is built for Linux systems, do not expect it
> to compile or run well on any other systems.

### Requirements

- A modern Linux distribution using XDG, or supplying `xdg-open`
  - I do not know what happens when you do not have access to `xdg-open`, opening files might not work.
- Rust compiler (`cargo`)
  - If you do not have the Rust compiler installed, follow the installation guide [here](https://doc.rust-lang.org/book/ch01-01-installation.html).

### Building from source

```bash
# Clone the repository
# run this command in a directory of your choosing
git clone https://github.com/Hi-1mYara/filewalker.git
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

## License

`filewalker` is licensed under the GNU General Public License Version 3
