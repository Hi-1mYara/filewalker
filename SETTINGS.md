# Settings

## Filesystem

### `starting_path`

| Required | Type |
|:--------:|:----:|
| No       | Path |

The starting path from which to launch. Defaults to `$HOME`. Can also be set once by appending the desired path to the executable like this: `filewalker [PATH]`.

```toml
starting_path = "/home/yara"
```

### `forbidden_paths`

| Required           | Type         |
|:------------------:|:------------:|
| Yes (can be empty) | Path (Array) |

Paths that filewalker is not allowed to move to. This has `/dev` by default, due to problems with indexing this particular directory.
This is technically required, but can just be empty.

```toml
forbidden_paths = ["/dev"]
```

### `show_hidden_files`

| Required | Type    |
|:--------:|:-------:|
| Yes      | Boolean |

Toggles the showing if hidden files and directories. Can also be toggled at runtime.

```toml
show_hidden_files = true
```

### `obey_git_ignore`

| Required | Type    |
|:--------:|:-------:|
| Yes      | Boolean |

Decides whether or not `.gitignore`'d files should show up while browsing. Can also be toggled at runtime.

```toml
obey_git_ignore = false
```
