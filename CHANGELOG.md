# Changelog

User-visible changes to FormSim. Each pull request with a user-visible change adds a line under
"Unreleased", with its task ID. A release moves those lines under its version and date.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions
follow [Semantic Versioning](https://semver.org/).

## Unreleased

### Added

- `formsim --version` prints the version (FS-009).
- Contact against rigid tools: a penalty force on each blank node from the tools' triangle meshes, with the open-boundary and crossing rules of the contact theory, and a check at t = 0 that lists the nodes that start inside a tool (FS-112).
- STL tools: binary and ASCII STL files are read in the unit the user states (mm, m or inch), welded into a triangle mesh with its contact normals, and searched for the closest point through a bounding-volume hierarchy (FS-107).
- Project files, `formsim-project.json` version 0: reading, writing and validation, where every error names its place (a JSON path, the `format` or `version` field, or a line and a column), its cause and its fix (FS-101).
- Results files (`.fsres`, container version 0): written record by record while a run goes on, read without copying through a memory map, and readable up to the last complete record after a crash; the format is specified byte by byte in `docs/formats/results.md` (FS-102).
