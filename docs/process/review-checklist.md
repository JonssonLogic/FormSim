# Review checklist

The reviewer goes through every item for every pull request
([reviewer.md](reviewer.md), step 4). An item that fails is a Must fix finding unless it says
otherwise.

## Specification

- [ ] Every acceptance criterion is met literally, with evidence in the pull-request body.
- [ ] The code matches the task description and the theory chapter: the formulas, the
      algorithm and the conventions.
- [ ] Every claim about "any", "every" or "all" inputs is tested at its edges: empty input,
      the extremes, and invalid input.
- [ ] Only the task's owned paths changed, plus the shared files of implementer.md's hard
      rules: a CHANGELOG line for a user-visible change, Cargo.toml and Cargo.lock for a
      dependency the task names, and the row of the task's ADR in docs/decisions/README.md.
      No contract, other task's test or tolerance changed without an approved ADR.
- [ ] No `#[ignore = "FS-NNN"]` of this task remains, and no test is newly ignored.
- [ ] No scope creep: nothing the task did not ask for.

## Numerics

- [ ] Units are mm, tonne, s, N and MPa. Frames and signs follow the theory chapter's
      conventions (stresses in the material frame; engineering shear strain γ).
- [ ] Solver state is f64. Only stored results are f32.
- [ ] Every tolerance names its source and reason.
- [ ] Reference values come from the task, the theory chapter or the verifier, never from the
      code's own output.
- [ ] `numerics` tasks: the implementation agrees with the verifier's values.

## Determinism and performance

- [ ] Results do not depend on hash order (no iteration over a `HashMap` or `HashSet` that
      affects results) or on the number of threads.
- [ ] Reductions run in a fixed order.
- [ ] Hot loops do not allocate or panic; they are pure functions over flat arrays.
- [ ] Hot-code changes (loops that run for every element, node or contact pair in each step;
      [workflow.md](workflow.md)) come with a before/after `cargo bench`. A slowdown above 5 %
      needs a reason.

## Code quality

- [ ] Errors are `Result`s with a cause and a fix. Nothing panics on user input.
- [ ] Public items are documented, and comments still match the code. A stale comment is a
      Should fix finding.
- [ ] Tests are independent of the implementation and fail with a clear message. Each test,
      the implementer's own as well as the scaffold's, fails the likeliest wrong
      implementation (a sign error, a factor of 2, a swapped order), not only a missing one,
      with a tolerance tight enough that a wrong value fails. On an implementation pull
      request, a test the implementer adds closes a gap in a scaffold test, and a scaffold
      tolerance that is too loose is a Follow-up.
- [ ] A new dependency is named in the task or ARCHITECTURE.md and has an allowed licence;
      cargo-deny passes.

## The project's rules

- [ ] No private names, no comparison with another simulation code, and no local paths in the
      code, the tests, the commit messages or the pull-request body.
- [ ] Student-facing errors are dialogs that give the cause and the fix. UI strings are in the
      string table.
- [ ] User-visible changes have a CHANGELOG entry.
- [ ] Commit messages read `FS-NNN: …` and end with a `Co-Authored-By` trailer (merge commits
      from origin/main excepted).
