# Third-Party Notices

RustBorderless is licensed under GPL-2.0-or-later. It depends on third-party
Rust crates whose licenses remain with their authors.

Direct dependencies include:

| Crate | License |
|---|---|
| eframe / egui | MIT OR Apache-2.0 |
| serde | MIT OR Apache-2.0 |
| toml | MIT OR Apache-2.0 |
| image | MIT OR Apache-2.0 |
| windows / windows-sys | MIT OR Apache-2.0 |

`Cargo.lock` contains the complete dependency graph. Run `cargo metadata` or
`cargo tree` to audit transitive licenses.

The application does not bundle Steam, Riot, or game cover artwork. Steam and
Riot icons are read from the user's local installation at runtime. Game names and
artwork shown in screenshots belong to their respective owners.

RustBorderless is not affiliated with Borderless Gaming, Steam, Valve, Riot
Games, or any game publisher.
