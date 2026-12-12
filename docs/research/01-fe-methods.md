# Planning research report: Solver technology: shell element, explicit, contact, adaptivity, springback, V&V

> Written by a research subagent during the FormSim planning session (December 2026).
> Published by FS-003 with light edits: recommendations to compare against other simulation
> codes and course-specific details were removed. The report names commercial codes only for
> what their public documentation says. The plan's decisions are in SPEC.md, ARCHITECTURE.md
> and `docs/decisions/`; where they differ from this report, they win.

# Solver technology for the sheet-forming package: research report (sections 1–8)

A statement with a citation comes from a source. A statement marked **J** is my own judgement or inference.

## 1. Shell element

**Recommendation (J).**
- **Explicit forming, ranked:**
  1. A 4-node corotational Reissner–Mindlin quad: Belytschko–Lin–Tsay frame, BWC warping correction, 2×2 in-plane Gauss points, Dvorkin–Bathe ANS transverse shear. This is the same class as ELFORM 16. Use NIP 7 and update thickness from σ₃₃ = 0. The same code should also offer a "fast mode" with 1-point integration and physical hourglass control (ELFORM 2 class).
  2. EBST1 rotation-free triangle.
  3. Solid-shell.
  4. Kirchhoff–Love subdivision or IGA shells.
- **Springback, ranked:**
  1. The same quad with a consistent tangent.
  2. EBST.
  3. Solid-shell.
- **One formulation can serve both.** With the same Gauss points in both solvers, the stress state is copied 1:1 and no mapping is needed.

**Why.**
- LS-DYNA type 16 costs about 2.5× the CPU of type 2 and has no hourglass modes. LS-DYNA recommends it for springback and implicit work, and type 2 for formability only.
- On NUMISHEET'05 BM2 (Vogel 2016):
  - switching ELFORM 16→2 cut CPU by 66 %; forming results were OK but springback deviated;
  - reducing NIP from 7 to 5 saved 20 %, and from 7 to 3 saved 40 %.
- EBST1 has translational DOFs only and one-point quadrature. It is the element behind Stampack and was validated on the S-rail (Oñate 2007).
- Explicit solid-shells have a time step limited by thickness unless selective mass scaling is used (Pagani 2014).
- No shell model captured ironing in the ESAFORM-2021 cup benchmark (Habraken 2022).
- J: the quad's refinement is local. EBST computes curvature from neighbour patches, and hanging nodes break those patches.

**Key references.**
- Belytschko, Lin & Tsay 1984, "Explicit algorithms for the nonlinear dynamics of shells", CMAME 42:225.
- Belytschko, Wong & Chiang 1992, "Advances in one-point quadrature shell elements", CMAME 96:93.
- Belytschko & Leviathan 1994, CMAME 113:321.
- Dvorkin & Bathe 1984, Eng. Comput. 1:77 (doi:10.1108/eb023562).
- Oñate, Flores & Neamtu 2007, "Enhanced rotation-free basic shell triangle" (doi:10.1007/978-1-4020-6577-4_14).
- Pagani, Reese & Perego 2014, CMAME 268:141.
- Textbook for implementers: Belytschko, Liu, Moran & Elkhodary 2014, *Nonlinear Finite Elements for Continua and Structures*.

**Pitfalls.**
- Warped elements need the BWC correction.
- Scale rotary inertia.
- The implicit solver needs a drilling stiffness.
- Hourglass settings shift springback.
- Feed the current thickness to contact.
- Provide a C0 triangle for transition elements.
- J: rotation-free elements may become limited by bending time step when element size h is below about 2t.

## 2. Explicit integration and speed-ups

**Recommendation (J).**
- Central difference, lumped mass, double precision (f64) for all state.
- Time step Δt = 0.9·L/c, with c = √(E/ρ(1−ν²)) and L = area / longest side (LS-DYNA theory).
- Speed levers, in this order:
  1. A virtual tool speed of 2–5 m/s with smooth ramps, accepted when kinetic energy is below 5 % of internal energy.
  2. Targeted conventional mass scaling (like DT2MS): add mass only to elements below the target time step, and report the added mass per region.
  3. Selective mass scaling (SMS), placed behind an abstract "apply M⁻¹" operator so it can be added in version 1.x.
- No subcycling.

**Why.**
- J: for rate-independent material, speeding the process up by λ is equivalent to scaling mass by λ².
- Abaqus quasi-static guidance: kinetic energy should be at most 5–10 % of internal energy.
- Vogel 2016, 4 cores:
  - adaptivity: −72 %
  - SMS at 15× time step: −80 %
  - tool speed 5→10 m/s: about −40 %
  - all settings combined: 67 h → 38 min
- SMS removes rigid translations from the added element mass. The resulting mass matrix is not diagonal, so each step needs a Jacobi-preconditioned CG solve, and its iteration count grows with the time-step factor.
  - Borrvall 2011, adaptive fender: speed-ups of 1.9/2.1/2.1/1.6× at time-step factors 5/10/15/20.
- Each refinement level halves the time step. Schweizerhof 2000 calls mass scaling ad hoc but much more efficient than subcycling.
- J:
  - With translations-only SMS, the added matrix is one scalar, Laplacian-like nodal matrix shared by x, y and z. That is cheap compared with 28 material points per element.
  - Single-precision (f32) positions fail because the per-step increment (about 2·10⁻⁷ m) is about 10⁻⁶ of the coordinate values.

**Key references.**
- Olovsson, Simonsson & Unosson 2005, "Selective mass scaling for explicit finite element analyses", IJNME 63:1436 (doi:10.1002/nme.1293).
- Tkachuk & Bischoff 2015, IJNME 101:435.
- Cocchetti, Pagani & Perego 2013, Comput. Struct. 127:39.
- Borrvall 2011, "SMS – Theory and Practice": https://lsdyna.ansys.com/wp-content/uploads/2025/02/borrvall.pdf
- Vogel, Fritz & Rimkus 2016, "Strategies to improve the efficiency of sheet metal forming simulations with LS-DYNA": https://lsdyna.ansys.com/wp-content/uploads/2025/02/strategies-to-improve-the-efficiency-of-sheet-metal-forming-simulations-with-ls-dyna.pdf

**Pitfalls.**
- Conventional mass scaling also loads rigid-body and low-frequency modes, which distorts tool forces. If the target time step is set at level-0 size, level-2 elements need 16× density.
- Monitor kinetic, hourglass and contact energy.
- Time scaling is invalid for rate-dependent material or friction.
- SMS must include the hanging-node and symmetry constraints.

## 3. Contact: one concrete scheme

**Recommendation (J).**
1. **Tool geometry:** CAD tessellation with exact CAD vertex normals exported by the SolidWorks add-in, with vertices duplicated along face boundaries. Build Nagata patches from these, and take the contact normal from the patch derivatives.
2. **Normal contact:** one-way penalty from blank nodes to tool.
   - Gap: g = (x−p)·n − (t_node/2 + tool_offset).
   - Force: F = k⟨−g⟩, with k = 0.1·m_node/Δt² using the scaled nodal mass.
   - Damping at 20 % of critical, applied in compression only.
3. **Friction:** Coulomb with elastic-slip regularization (return mapping), μ = 0.125, behind a pluggable μ(p, v, ε_p) interface.
4. **Contact search:** tools only translate, so map each node into the tool frame as x − d(t).
   - Build one AABB bounding-volume hierarchy per tool, once.
   - Keep candidate lists per node with a margin, refreshed when the node's relative travel exceeds half the margin.
   - Project onto the Nagata patch with Newton iterations, starting from the flat-triangle projection.
5. **Force-controlled blankholder:** a 1-DOF rigid body in the same time loop.

**Penalty vs kinematic contact (J).** Kinematic or defense-node methods (Heinstein 2000) complicate force-controlled blankholders, nodes pinched between two tools, and SMS. That is why I recommend penalty.

**Other surface options (J).** Phong and PN triangles interpolate normals separately from the geometry. Direct NURBS contact (as in DD3IMP, Oliveira 2008) needs a CAD kernel in Rust, so I would defer it.

**Why.**
- Faceted tools cause contact-force oscillations and springback that depends on the tool mesh. With Nagata patches the results become nearly independent of the tool mesh (Hama 2008; Neto 2014 and 2017).
- Nagata is local and needs only nodal positions and normals (Nagata 2005). CAD-derived normals improve it (Neto 2013).
- LS-DYNA:
  - its SMOOTH option fits a smooth tool surface;
  - contact damping (VDC) was introduced for forming, with about 20 suggested;
  - the SOFT=1 penalty stiffness comes from nodal mass / Δt²;
  - one-way forming contact is the recommended type.
- Friction that depends on pressure and strain improves draw-in prediction (Hol 2012; Sigvant 2016).

**Key references.**
- Nagata 2005, "Simple local interpolation of surfaces using normal vectors", CAGD 22:327.
- Neto et al. 2014, "Applying Nagata patches to smooth discretized surfaces used in 3D frictional contact problems", CMAME 271:296.
- Neto, Oliveira & Menezes 2017, "Surface smoothing procedures in computational contact mechanics", ACME 24:37.
- Hama et al. 2008, IJMS 50:175.
- Hol et al. 2012, Wear 286–287:66.
- LS-DYNA contact guidance: https://lsdyna.ansys.com/?p=13168

**Pitfalls.**
- Define tool offsets explicitly:
  - CAD is the real tool face → offset 0;
  - tools built from one part surface → offset t;
  - LS-DYNA eZ-Setup default → 1.1t.
- Use the current blank thickness.
- One-way contact misses tool features smaller than the blank elements.
- Auto-position the tools before the run.
- Handle the degenerate Nagata edge cases (Neto 2013, CAD 45:639).

## 4. Adaptive refinement

**Recommendation (J).**
- **Data structure and rules:**
  - forest of quadtrees with 1→4 splits for quads and triangles;
  - at most 2 levels (3 optional);
  - at most one hanging node per edge (2:1 balance);
  - a hanging node is the mean of its edge end nodes, for translations and rotations, and its force and mass are split ½–½;
  - refine only, with no coarsening (fusion).
- **Check about every 1 mm of stroke.** Refine an element if either holds:
  - the angle between neighbour normals exceeds 5–10°;
  - look-ahead: a tool is within distance d_LA and h > θ·R_tool, with θ ≈ 0.2 rad and R taken from the Nagata or CAD curvature.
- **State transfer:**
  - parent Gauss point i goes to child i (all of its points and history);
  - thickness is copied;
  - velocities of new nodes are interpolated.
- **For springback:** keep the refined mesh and treat hanging nodes as eliminated constraints.

**Why.**
- LS-DYNA splits elements 1→4 and allows one level per step, which keeps the one-hanging-node rule.
- The angle indicator is robust (Belytschko et al. 1989).
- Look-ahead gave the best accuracy for 8 % more CPU than the 2-pass strategy: 83 vs 77 min, with 1-pass at 40 min (Schweizerhof 2000).
- More refinement levels accumulate error, especially in springback (LS-DYNA guidance).

**Key references.**
- Belytschko, Wong & Plaskacz 1989, "Fission–fusion adaptivity in finite elements for nonlinear dynamics of shells", Comput. Struct. 33:1307.
- Schweizerhof et al. 2000, 6th International LS-DYNA Users Conference: https://publikationen.bibliothek.kit.edu/16432000/809922

**Pitfalls.**
- Refining late, while in contact, puts the new mid-edge nodes inside the tool by the sagitta h²/8R; for h = 4 mm and R = 5 mm that is 0.4 mm. This causes force spikes and dimples.
- Balance the tree before splitting.
- Recompute nodal masses.
- Use a deterministic element ordering.

## 5. Implicit springback

**Recommendation (J).**
- Static Newton–Raphson with a consistent elastoplastic plus geometric tangent, and line search.
- Same mesh, element and Gauss points as forming.
- 3-2-1 supports in a stiff region, or inertia relief.
- Release the contact forces in 1–10 adaptive steps, f_ext = (1−λ)·f_contact, or use LS-DYNA-style stabilization springs that decay to zero.
- Fall back to arc-length or implicit dynamics if snap-through occurs.
- Supernodal sparse LDLᵀ: faer (pure Rust) or MKL PARDISO via FFI.
- f64 and NIP 7.
- Later material upgrades: a chord modulus E(ε̄p) and Yoshida–Uemori kinematic hardening.

**Why.**
- Static implicit is more accurate than dynamic explicit for S-rail springback (Lee, Yoon & Yang 1999).
- LS-DYNA's convergence aids are multiple steps, the stabilization scale, solver choice and constraint choice. LS-DYNA requires double precision for springback.
- Conventional through-thickness integration may need about 50 points; adaptive integration with 7 points beat 50 (Burchitz & Meinders 2008; see also Wagoner & Li 2007).
- Young's modulus drops with prestrain (Yoshida 2002).
- J: 50k–300k DOF factor in seconds to minutes on a laptop. Iterative solvers (CG, AMG) struggle with thin-shell conditioning.

**Key references.**
- Lee, Yoon & Yang 1999, "Comparative investigation into the dynamic explicit and the static implicit method for springback of sheet metal stamping", Eng. Comput. 16:347.
- Wagoner & Li 2007, "Simulation of springback: through-thickness integration", IJP 23:345.
- Burchitz & Meinders 2008, IJNME 75:533.
- Yoshida, Uemori & Fujiwara 2002, IJP 18:633.

**Pitfalls.**
- A singular stiffness from the drilling DOF.
- Over-constraining the part.
- Residual dynamics at the end of forming.
- Negative pivots in the factorization; check the matrix inertia.
- Trimming before springback.

## 6. One-step inverse

**Recommendation (J).** Worth adding later as a separate module, for blank outline development and feasibility checks (thinning, FLD) in seconds. It can reuse the triangles, material model and Newton solver. It is not for springback.

**Why.** The inverse approach maps the known final part back onto the flat blank using deformation-theory plasticity (Guo, Batoz, Detraux & Duroux 1990, IJNME 30:1385; Batoz, Guo & Mercier 1998, Eng. Comput. 15:864). Commercial equivalents include LS-DYNA \*CONTROL_FORMING_ONESTEP, AutoForm OneStep and FTI.

**Pitfalls.** It ignores strain path, and binder and drawbead effects are only approximated by restraining forces.

## 7. Verification and validation

**Recommendation (J).** Climb a ladder: patch tests → linear obstacle course → nonlinear shells → forming benchmarks.

**Shell tests with reference values.**
- **Patch tests** (MacNeal & Harder 1985, FEAD 1:3):
  - plate 0.24×0.12, t = 0.001, E = 10⁶, ν = 0.25;
  - interior nodes at (0.04,0.02), (0.18,0.03), (0.16,0.08), (0.08,0.08);
  - membrane case: u = 10⁻³(x+y/2), v = 10⁻³(y+x/2) → σx = σy = 1333, τ = 400;
  - bending case: w = 10⁻³(x²+xy+y²)/2 → mx = my = 1.111·10⁻⁷, surface σ = ±0.667, τ = ±0.200.
- **Scordelis–Lo roof:** 0.3024 is the usual normalization value. The theoretical value quoted is 0.3086, and Krysl & Chen 2022 (doi:10.1007/s11831-022-09798-5) give 0.3006 for shear-rigid shells.
- **Pinched hemisphere (18° hole):** 0.0940; the lower bound is 0.0924.
- **Pinched cylinder with diaphragms:** 1.8248·10⁻⁵; a refined value is 1.82716·10⁻⁵.
- **Large rotations:** Sze, Liu & Lo 2004, "Popular benchmark problems for geometric nonlinear analysis of shells", FEAD 40:1551, with tabulated curves: https://hub.hku.hk/bitstream/10722/54269/2/92945.pdf

**Forming benchmarks.**
- **NUMISHEET'93 U-channel:** blank 350×35×0.78 mm, R5 tools, 70 mm stroke, BHF 2.45 kN, μ = 0.144. The Abaqus example "Springback of two-dimensional draw bending" includes input files. NUMISHEET 2011 BM4 reuses this geometry with DP780, with and without 8 % pre-strain (AIP 1383:1064).
- **NUMISHEET'96 S-rail:** geometry and data are in the proceedings (Lee, Kinzel & Wagoner, eds., 1996). Simulation–experiment comparisons are in Lee 1999 and Oñate 2007.
- **Earing:**
  - Yoon et al. 2006, IJP 22:174: AA2090-T3, 6 ears.
  - ESAFORM-2021 cup (Habraken 2022, IJMF 15:61, open access): AA6016-T4, 4 ears, mean height 34.10 mm, amplitude 2.29 mm. It includes ironing, which shells cannot capture.
- **NUMISHEET 2005 BM2 cross member:** AA5182-O, 1.6 mm, 200 kN. Measured draw-ins d1–d6 are 62.2/51.8/56.0/73.7/57.6/47.8 mm (from Vogel 2016).
- **Later NUMISHEET benchmarks:**

| Year | Benchmarks | Proceedings |
|---|---|---|
| 2014 | BM2 draw/redraw springback; BM4 wrinkling in cup drawing | AIP 1567 |
| 2016 | BM1 cup–redraw–expansion failure; BM2 aluminium panel springback; BM3 split-ring warm forming | J. Phys. Conf. Ser. 734 (open access) |
| 2018 | BM2 thick-steel cup | J. Phys. Conf. Ser. 1063 |
| 2022 | Twist-die panel springback, DP980 and AA6xxx | Springer |
| 2025 | T-node industrial benchmark (CC BY 4.0) | Zenodo, doi:10.5281/zenodo.17662411 |

## 8. Why commercial codes are fast (published information only)

- **LS-DYNA:** 1-point shells, NIP 3–5 for formability, coarse-to-fine adaptivity with fusion, conventional and selective mass scaling, raised tool speed, and MPP parallelism. Combined, these gave about 100× (Vogel 2016).
- **AutoForm:** implicit integration with uncoupled, well-conditioned equations, which makes the linear solves cheaper (Kubli & Reissner 1995, JMPT 50:292). Its element is unpublished, and its benchmark wins are reported by the vendor.
- **Stampack:** explicit with rotation-free EBST1 triangles plus adaptivity (Oñate 2007).
- **PAM-STAMP:** I found only marketing-level information.
- J: the common pattern is cheap elements early, refinement only where the tools demand it, monitored inertia scaling, and smooth tool surfaces.

**Not verified:** AutoForm and PAM-STAMP internals, and the full NUMISHEET'96 S-rail specification.

## Top 10 decisions

1. Use a corotational quad with 2×2 integration and ANS shear (ELFORM 16 class) and NIP 7, plus a 1-point fast mode in the same code.
2. Use the same element and Gauss points for springback, so no state mapping is needed.
3. Explicit solver: central difference, lumped mass, f64 everywhere.
4. Speed: virtual tool speed plus targeted conventional mass scaling now; SMS next, behind an M⁻¹ operator; no subcycling.
5. Contact: one-way penalty with k = 0.1·m/Δt², 20 % damping, and explicit thickness and tool offsets.
6. Tools: Nagata patches with exact CAD normals from the add-in.
7. Contact search: a static bounding-volume hierarchy per tool, in the tool frame, with per-node candidate lists.
8. Adaptivity: 1→4 quadtree, at most 2–3 levels, 2:1 balance, angle plus tool-curvature look-ahead, refine only.
9. Springback: Newton with line search, staged release, 3-2-1 supports, sparse direct LDLᵀ.
10. Build the verification ladder into automated regression runs; add the one-step inverse later.
