# Changelog

User-visible changes to FormSim. Each pull request with a user-visible change adds a line under
"Unreleased", with its task ID. A release moves those lines under its version and date.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions
follow [Semantic Versioning](https://semver.org/).

## Unreleased

### Added

- `formsim --version` prints the version (FS-009).
- STL tools: binary and ASCII STL files are read in the unit the user states (mm, m or inch), welded into a triangle mesh with its contact normals, and searched for the closest point through a bounding-volume hierarchy (FS-107).
- Project files, `formsim-project.json` version 0: reading, writing and validation, where every error names its place (a JSON path, the `format` or `version` field, or a line and a column), its cause and its fix (FS-101).
