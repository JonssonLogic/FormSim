# formsim-project.json, version 0

The project file: one per project folder, next to the geometry and the `runs/` folder
(ARCHITECTURE.md, "Data flow"). It holds the blank, the material, the tools with their roles
and motions, the boundary of the blank and the settings of the forming run. Version 0 holds
what the M1 dome-stretch test needs and nothing more; FS-501 extends it to version 1 with a
migration.

The file is a contract (ARCHITECTURE.md, "Contracts"). [ADR-0009](../decisions/0009-project-schema-v0.md)
records version 0 and the options weighed; `formsim-model` reads, writes and validates it
(`Project::from_json`, `Project::to_json` and `Project::validate`).

## The file

- **JSON** (RFC 8259) in UTF-8. A byte order mark at the start is ignored.
- **`format` and `version` come first**, and they are read before anything else, so that a
  file of another kind or a newer version gives that error, and not an error about a field
  this version does not know.
- **Unknown fields are errors,** at every level, and so is a field that appears twice in one
  object: a misspelt optional field would otherwise be ignored, and the project would run
  with its default.
- **Optional fields** may be left out; reading fills in their defaults. **FormSim writes
  every field,** defaults included, so that changing a default later does not change what an
  existing file means. The default end time is a rule, `"end_of_last_motion"`, and FormSim
  writes the rule, not the time it gives.
- **What FormSim writes:** the fields in the order of the tables below, two spaces of
  indentation, one field or array item per line except arrays of numbers, which stay on one
  line, `\n` line ends and a final newline. Numbers are written in the shortest form that
  reads back to the same f64, so a value survives writing and reading bit for bit.
- **Numbers:** any JSON number where a number is expected; a count (NIP, the number of output
  states) and the version are whole numbers written without a decimal point or exponent, such
  as `7`, not `7.0`. JSON has no NaN or infinity, and a number too large for f64 is an error.
- **Choices between kinds** (the blank's shape, the hardening law, the geometry, the motion,
  the yield function) are objects with a `type` field, whose other fields depend on the type.
- **Names** of tools are free text for the user. Nothing reads meaning into a tool's name or
  its file name: the role comes only from the `role` field (R-GEO-05).

## Units

FormSim's own (ADR-0005): mm, tonne, s, N and MPa. The density is in t/mm³: steel's is
7.85e-9 t/mm³, and 7850 (kg/m³) is a thousand billion times too large. Velocities are in
mm/s and times in s.

## Example

A dome stretch: a circular blank clamped at its rim, a punch that moves up along +Z, a fixed
die ring whose normals the project flips, and a blankholder that moves down. It sets every
field, some to values other than their defaults, and it is written exactly as FormSim writes
it. The tests of `formsim-model` read this block.

```json
{
  "format": "formsim-project",
  "version": 0,
  "blank": {
    "shape": {
      "type": "circle",
      "centre": [0.0, 0.0],
      "radius": 50.0
    },
    "z": 0.0,
    "thickness": 1.0,
    "element_size": 2.0
  },
  "material": {
    "density": 7.85e-9,
    "youngs_modulus": 207000.0,
    "poissons_ratio": 0.28,
    "yield_function": {
      "type": "von_mises"
    },
    "hardening": {
      "type": "table",
      "points": [
        [0.0, 300.0],
        [0.01, 340.0],
        [0.05, 400.0],
        [0.2, 480.0]
      ]
    }
  },
  "tools": [
    {
      "name": "Dome punch",
      "role": "punch",
      "geometry": {
        "type": "stl",
        "file": "tools/punch.stl",
        "unit": "mm"
      },
      "flip_normals": false,
      "motion": {
        "type": "prescribed",
        "axis": [0.0, 0.0, 1.0],
        "stroke": 20.0,
        "speed": 2000.0,
        "ramp_time": 0.001
      }
    },
    {
      "name": "Die ring",
      "role": "die",
      "geometry": {
        "type": "stl",
        "file": "tools/die.stl",
        "unit": "mm"
      },
      "flip_normals": true,
      "motion": {
        "type": "fixed"
      }
    },
    {
      "name": "Blankholder",
      "role": "blankholder",
      "geometry": {
        "type": "stl",
        "file": "tools/blankholder.stl",
        "unit": "m"
      },
      "flip_normals": false,
      "motion": {
        "type": "prescribed",
        "axis": [0.0, 0.0, -1.0],
        "stroke": 2.0,
        "speed": 1000.0,
        "ramp_time": 0.0005
      }
    }
  ],
  "boundary": {
    "clamp": "all"
  },
  "forming": {
    "end_time": 0.012,
    "time_step_factor": 0.8,
    "thickness_integration_points": 5,
    "hourglass": {
      "membrane": 0.05,
      "bending": 0.04,
      "transverse": 0.03
    },
    "output_states": 24
  }
}
```

## Fields

Each table lists the fields of one object in the order FormSim writes them. "Required" means
the field has no default. The rules are those that `Project::validate` checks; the name in
brackets is the rule's `ProblemKind`. Every number must also be finite (`NotFinite`), which
matters only for a project built in memory, because a JSON file cannot hold NaN or infinity.

### Top level

| Field | Type | Unit | Default | Meaning and rule |
|---|---|---|---|---|
| `format` | string | – | required | `"formsim-project"` |
| `version` | whole number | – | required | `0` |
| `blank` | object | – | required | The blank, [below](#blank) |
| `material` | object | – | required | The blank's material, [below](#material) |
| `tools` | array of objects | – | required | The rigid tools, [below](#tools); at least one (`NoTools`) |
| `boundary` | object | – | required | What holds the blank's boundary nodes, [below](#boundary) |
| `forming` | object | – | every field's default | The settings of the forming run, [below](#forming) |

### blank

A blank generated in the plane z = z0, with the normal +Z (docs/theory/mesh.md).

| Field | Type | Unit | Default | Meaning and rule |
|---|---|---|---|---|
| `shape` | object | – | required | The outline: a rectangle or a circle, below |
| `z` | number | mm | required | z0, the plane's z coordinate |
| `thickness` | number | mm | required | The initial thickness t0; > 0 (`ThicknessNotPositive`) |
| `element_size` | number | mm | required | The target element size h; > 0 (`ElementSizeNotPositive`) |

`shape` with `"type": "rectangle"`, the rectangle [x0, x0 + W] × [y0, y0 + H]:

| Field | Type | Unit | Default | Meaning and rule |
|---|---|---|---|---|
| `type` | string | – | required | `"rectangle"` |
| `corner` | 2 numbers | mm | required | (x0, y0), the corner with the smallest x and y |
| `width` | number | mm | required | W, along x; > 0 (`BlankSizeNotPositive`) |
| `height` | number | mm | required | H, along y; > 0 (`BlankSizeNotPositive`) |

`shape` with `"type": "circle"`:

| Field | Type | Unit | Default | Meaning and rule |
|---|---|---|---|---|
| `type` | string | – | required | `"circle"` |
| `centre` | 2 numbers | mm | required | The centre (x, y) |
| `radius` | number | mm | required | R; > 0 (`BlankSizeNotPositive`) |

### material

Given inline; the material library comes with FS-206. The rules are those of
docs/theory/material.md.

| Field | Type | Unit | Default | Meaning and rule |
|---|---|---|---|---|
| `density` | number | t/mm³ | required | ρ (steel: 7.85e-9); > 0 (`DensityNotPositive`) |
| `youngs_modulus` | number | MPa | required | E; > 0 (`YoungsModulusNotPositive`) |
| `poissons_ratio` | number | – | required | ν; 0 ≤ ν < 0.5 (`PoissonsRatioOutOfRange`) |
| `yield_function` | object | – | required | `{"type": "von_mises"}`, the only yield function of version 0 |
| `hardening` | object | – | required | σy(ε̄p): a table or Swift's law, below |

`hardening` with `"type": "table"`, linear between the points:

| Field | Type | Unit | Default | Meaning and rule |
|---|---|---|---|---|
| `type` | string | – | required | `"table"` |
| `points` | array of [ε̄p, σy] | –, MPa | required | At least two points (`TooFewTablePoints`); the first ε̄p is 0 (`FirstPlasticStrainNotZero`); ε̄p strictly increasing (`PlasticStrainNotIncreasing`); σy > 0 (`YieldStressNotPositive`) and never decreasing (`YieldStressDecreasing`) |

`hardening` with `"type": "swift"`, σy = K (ε0 + ε̄p)ⁿ:

| Field | Type | Unit | Default | Meaning and rule |
|---|---|---|---|---|
| `type` | string | – | required | `"swift"` |
| `k` | number | MPa | required | K; > 0 (`SwiftKNotPositive`) |
| `eps0` | number | – | required | ε0; > 0 (`SwiftEps0NotPositive`) |
| `n` | number | – | required | n; 0 ≤ n < 1 (`SwiftExponentOutOfRange`) |

### tools

An array of tools, at least one (`NoTools`). Each tool:

| Field | Type | Unit | Default | Meaning and rule |
|---|---|---|---|---|
| `name` | string | – | required | Free text for the user, never interpreted; unique among the tools, compared exactly (`DuplicateToolName`, reported at the later tool) |
| `role` | string | – | required | `"die"`, `"punch"` or `"blankholder"`; only this field gives a tool its role |
| `geometry` | object | – | required | The tool's surface, below |
| `flip_normals` | true or false | – | required | Flip the surface's normals: the user's choice of the contact side (docs/theory/geometry.md#normals) |
| `motion` | object | – | required | Fixed or prescribed, below |

`geometry` with `"type": "stl"` (docs/theory/geometry.md#stl-import):

| Field | Type | Unit | Default | Meaning and rule |
|---|---|---|---|---|
| `type` | string | – | required | `"stl"` |
| `file` | string | – | required | The STL file's path relative to the project folder, with `/` between folders |
| `unit` | string | – | required, no default | The unit of the file's coordinates, which STL does not record: `"mm"`, `"m"` or `"inch"` (R-GEO-03) |

Whether the file exists and can be read is checked when the project is opened (FS-111), not
here.

`motion` with `"type": "fixed"` has no other field: the tool does not move.

`motion` with `"type": "prescribed"`: the stroke with half-cosine ramps of
docs/theory/explicit.md#tool-motion, along the axis, starting at t = 0. It ends at
T = S/V + tr, which must be a finite number greater than 0 (`MotionEndOutOfRange`, reported
at the motion, `/tools/i/motion`). Only extreme values break this rule: S/V + tr overflows,
as with S = 1e300 mm at V = 1e-300 mm/s, or S/V underflows to 0 with tr = 0.

| Field | Type | Unit | Default | Meaning and rule |
|---|---|---|---|---|
| `type` | string | – | required | `"prescribed"` |
| `axis` | 3 numbers | – | required | The direction of the motion in the global frame; its length does not matter, because FormSim normalises it; not zero (`ZeroAxis`) |
| `stroke` | number | mm | required | S, the distance along the axis; > 0 (`StrokeNotPositive`) |
| `speed` | number | mm/s | 2000 | V, the speed between the ramps; > 0 (`SpeedNotPositive`) |
| `ramp_time` | number | s | 0.001 | tr, the time of each ramp; ≥ 0, where 0 means no ramps (`RampTimeNegative`); S ≥ V·tr, evaluated as `stroke >= speed * ramp_time` (`StrokeShorterThanRamps`, reported at `ramp_time`) |

### boundary

| Field | Type | Unit | Default | Meaning and rule |
|---|---|---|---|---|
| `clamp` | string | – | required | The degrees of freedom held fixed at the blank's boundary nodes: `"none"`, `"translations"` (the rotations stay free) or `"all"` (all six) |

### forming

| Field | Type | Unit | Default | Meaning and rule |
|---|---|---|---|---|
| `end_time` | number or `"end_of_last_motion"` | s | `"end_of_last_motion"` | When the run stops: a time > 0 (`EndTimeNotPositive`), or the end of the last motion, the largest S/V + tr over the prescribed motions, which needs a tool that moves (`EndTimeRequired`) |
| `time_step_factor` | number | – | 0.9 | The factor on the smallest element time step; 0 < factor ≤ 1 (`TimeStepFactorOutOfRange`) |
| `thickness_integration_points` | whole number | – | 7 | NIP, the Gauss points through the thickness (docs/theory/shell.md#through-thickness-integration); 3 to 9 (`IntegrationPointsOutOfRange`) |
| `hourglass` | object | – | every coefficient's default | The hourglass coefficients, below |
| `output_states` | whole number | – | 20 | The number of states written after the initial state, at equal intervals of time; at least 1 (`NoOutputStates`) |

A left-out end time reads as `"end_of_last_motion"`, and FormSim writes the rule, not the
time it gives. So the end follows the motions: a stroke lengthened after the project is
saved, in FormSim or by a script that edits the file, lengthens the run too. The time is
computed from the motions when the run starts; a motion that breaks a timing rule has no
end, and its problem is reported at the motion.

`hourglass`, the coefficients rm, rb and rw of docs/theory/shell.md#hourglass-control
(Belytschko, Lin and Tsay 1984 give the range 0.01 to 0.05). They are dimensionless: each
scales an hourglass stiffness of the element.

| Field | Type | Unit | Default | Meaning and rule |
|---|---|---|---|---|
| `membrane` | number | – | 0.05 | rm; 0 < rm ≤ 0.1 (`HourglassCoefficientOutOfRange`) |
| `bending` | number | – | 0.05 | rb; 0 < rb ≤ 0.1 (`HourglassCoefficientOutOfRange`) |
| `transverse` | number | – | 0.05 | rw, for the transverse (w) mode; 0 < rw ≤ 0.1 (`HourglassCoefficientOutOfRange`) |

## Reading

`Project::from_json` reads in this order and stops at the first error (`ReadError`):

1. The JSON syntax (`Syntax`, with the line, and the column in characters, both from 1, as
   an editor counts them).
2. The top level is an object (`WrongType`).
3. `format`, then `version` (`UnknownFormat`, `UnsupportedVersion`, each naming the value
   found and the version supported), and neither may appear twice (`DuplicateField`).
4. Then each object from the top down: a field that appears twice (`DuplicateField`), for a
   choice between kinds its `type`, then the first field, in document order, that the
   object may not have: one that only another kind of the choice has
   (`FieldOfAnotherKind`, which names the kinds that have it, such as `axis` in a fixed
   motion) or one that no kind has (`UnknownField`). Then its fields in the order of the
   tables above (`MissingField`, `WrongType`).

A syntax error names its line and column, and `UnknownFormat` and `UnsupportedVersion` name
the `format` or the `version` field. Every other error names the JSON pointer (RFC 6901) of
its field, such as `/tools/1/motion/stroke`.

Reading does not check the rules: `Project::validate` reports every broken rule, each with
the JSON pointer of its field, in the order the fields appear in the written file. Each rule
is checked on its own value, so one invalid value gives one problem: a number that is not
finite gives `NotFinite` and nothing else, and a rule that combines values (S ≥ V·tr, a
motion's end, the order of a table's points) is checked only on values that pass their own
rules. A motion's end is checked only when S ≥ V·tr holds, and it comes after the motion's
fields, from which it is computed.

## Versions

The `version` is a whole number. Every change to the format, even a new optional field,
increments it, because a reader rejects the fields it does not know. FormSim reads its own
version and, from FS-501 on, migrates older versions forward; it rejects a newer version with
an error that names the version found and the version it reads.
