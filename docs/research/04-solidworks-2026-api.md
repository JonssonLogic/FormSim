# Planning research report: SOLIDWORKS 2026 add-in API

> Written by a research subagent during the FormSim planning session (December 2026).
> Published by FS-003 with light edits. The plan's decisions are in SPEC.md, ARCHITECTURE.md
> and `docs/decisions/`; where they differ from this report, they win. The add-in's theory
> chapter will collect the pitfalls below when the add-in work starts.

## SOLIDWORKS 2026 add-in research report

**What this rests on.** I checked every signature below against the SOLIDWORKS 2026 interop DLLs installed on the planning machine (version 34.5.2.604) and checked behaviour against the 2026 help pages. Nothing was run in SOLIDWORKS, so each **[T]** item is an open question to test early. **[V]** marks a verified fact with its source; **[J]** marks my judgement.

API help URL pattern: `https://help.solidworks.com/2026/english/api/sldworksapi/SolidWorks.Interop.sldworks~SolidWorks.Interop.sldworks.<Interface>~<Member>.html`

### 1. .NET version, interop assemblies, registration

**[V]**
- **SOLIDWORKS 2026 runs on .NET Framework 4.8.1.**
  - All 88 SOLIDWORKS .NET DLLs I sampled target v4.8.1, and the install ships no .NET Core runtime.
  - The 2026 API release notes say nothing about .NET 8.
- **.NET 8 in-process works for some people but is unofficial.** The method is `EnableComHosting` plus `regsvr32 X.comhost.dll` ([sample](https://github.com/Klaus-fischer/SolidWorksApi.net8.sample)). Known problems ([SolidDNA #85](https://github.com/CAD-Booster/SolidDNA/issues/85)):
  - It is "not officially supported".
  - Only one .NET Core runtime can load per process, and the first such add-in decides which.
  - WPF crashes have been reported.
  - xCAD's advice: "recommended to use .NET Framework… where possible" ([xCAD registering](https://xcad.xarial.com/extensions/registering/)).
- **Interop DLLs:** `C:\Program Files\SOLIDWORKS Corp\SOLIDWORKS\api\redist\SolidWorks.Interop.{sldworks,swconst,swpublished}.dll`.
  - They are not in the GAC, so copy them next to the add-in DLL.
  - `redist.txt` allows redistributing them unmodified.
- **Add-in entry points:**
  - `bool ConnectToSW(object ThisSW, int Cookie)` and `bool DisconnectFromSW()`.
  - Inside `ConnectToSW`, call `SetAddinCallbackInfo2(long ModuleHandle, object AddinCallbacks, int Cookie)`.
- **Registration** ([Using SwAddin](https://help.solidworks.com/2026/english/api/sldworksapiprogguide/Overview/Using_SwAddin_to_Create_a_SOLIDWORKS_Addin.htm)):
  - Key `HKLM\SOFTWARE\SolidWorks\AddIns\{CLSID}`. Its default value 1 means "loads when the user starts". Add `Description` and `Title` values.
  - Optional per-user key `HKCU\Software\SolidWorks\AddInsStartup\{CLSID}` as a DWORD ([CodeStack](https://www.codestack.net/solidworks-api/deployment/manual/)).
  - Use the 64-bit `%WINDIR%\Microsoft.NET\Framework64\v4.0.30319\regasm.exe /codebase`.
  - COM registration fails under `dotnet build` (MSB4803, [msbuild#3986](https://github.com/microsoft/msbuild/issues/3986)). Use MSBuild.exe or a post-build regasm step.
- **Frameworks:**
  - xCAD.NET ([NuGet](https://www.nuget.org/packages/Xarial.XCad.SolidWorks)): 0.8.3 stable (Feb 2026), 0.9.0-alpha (Nov 2026), MIT licence.
  - SwEx: deprecated, with the note "replace with xcad.net".
  - [CADBooster.SolidDna](https://www.nuget.org/packages/CADBooster.SolidDna): 4.0.0 (Feb 2026), MIT, targets net48.

**[J]**
- Use an SDK-style project targeting `net48`, x64.
- Reference the redist DLLs with `<EmbedInteropTypes>false</EmbedInteropTypes>` (xCAD's [build-errors](https://xcad.xarial.com/extensions/build-errors/) page advises this) and `Private=true`.
- Write against the raw API. The official examples cover it and AI agents know it best; xCAD is still 0.x.
- Keep dependencies to a minimum:
  - Binding redirects in an add-in's `.dll.config` are ignored.
  - SOLIDWORKS already loads Newtonsoft.Json 13.0.0.0.
  - Use `AppDomain.AssemblyResolve` if you need to redirect versions.

### 2. User interface

**[V]**
- **Task pane:** `CreateTaskpaneView3(object ImageList /*string[] 20..128 px*/, string ToolTip)`, then `ITaskpaneView.DisplayWindowFromHandlex64(long)` with a WinForms UserControl. Put WPF inside an `ElementHost`.
- **Tab next to the model view:** `IModelViewManager.DisplayWindowFromHandlex64(string Name, long hwnd, bool SplitWindow)`.
- The official example [Add .NET Controls… (C#)](https://help.solidworks.com/2026/english/api/sldworksapi/Add_.NET_Controls_to_SOLIDWORKS_Using_an_Add-in_Example_CSharp.htm) shows the task pane, the model-view tab and an embedded window in a PropertyManager page (`swControlType_WindowFromHandle`).
- **PropertyManager page:**
  - Create it with `CreatePropertyManagerPage(string Title, int Options, object Handler, out int Errors)`. The handler implements `IPropertyManagerPage2Handler9` and must be ComVisible.
  - The help says to set `swPropertyManagerOptions_LockedPage` (4), or SOLIDWORKS "might crash" when a handler closes the page.
  - Add controls with `AddControl2(int ID, short ControlType, string Caption, short LeftAlign, int Options, string Tip)`. Selection box = `swControlType_Selectionbox` (9).
- **Selection boxes:**
  - Filters: `SetSelectionFilters(int[]{swSelFACES=2, swSelSURFACEBODIES=75, swSelSOLIDBODIES=76, swSelSKETCHREGION=95})`.
  - `Mark` must be a power of two, one per role, set before `Show2`.
  - Colour: `SetSelectionColor(true, swSystemColorsSelectedItem1..6 = 104,105,106,209,613,614)`. Only these six colours are allowed, and it must also be set before `Show2`.
  - When faces and bodies are both in the filter, faces win. Use `swSelSOLIDBODIESFIRST` (81) or `swSelSURFBODIESFIRST` (78) to pick bodies first.
  - Read the picks with `ISelectionMgr.GetSelectedObjectCount2(mark)` and `GetSelectedObject6(i, mark)`.
- **Ribbon tab:**
  1. `GetCommandManager(Cookie)`.
  2. `GetGroupDataFromRegistry(id, out object)`.
  3. `CreateCommandGroup2(int UserID, string Title, string ToolTip, string Hint, int Position, bool IgnorePreviousVersion, out int Errors)`.
  4. `AddCommandItem2(Name, Pos, Hint, Tip, ImgIdx, "OnCmd(1)", "OnEnable", UserID, MenuTBOption)`.
  5. Set `IconList`/`MainIconList` (6 sizes), then `Activate()`.
  6. `AddCommandTab(docType, name).AddCommandTabBox().AddCommands(ids, textStyles)`.
  - Callbacks are method names taking zero or one string argument. If the set of commands changes, use a new UserID.
- **Remembering picks:** `GetPersistReference3(obj)` and `GetObjectByPersistReference3(object, out int)`. Store the result as base64 in the project file.

**[J]**
- **Role assignment:** one PropertyManager page with one selection box per role.
  - Controls cannot be added after the page is shown, so pre-create several punch and blankholder boxes and toggle `IPropertyManagerPageControl.Visible`.
  - The task pane holds the project list and the export, launch and results buttons.
- **Keeping roles colour-coded after the page closes:**
  - Display temporary sheet bodies over the faces (`IFace2.CreateSheetBody()`, then `IBody2.Display3`), or use the colorizer from §4.
  - Don't use face appearances; they modify the student's file.
- **Pitfalls:**
  - SOLIDWORKS keyboard shortcuts steal keystrokes from hosted text boxes ([angelsix#121](https://github.com/angelsix/solidworks-api/issues/121)).
  - Event handlers must return 0, and the objects raising events must stay referenced.
  - Callbacks from the external program must be marshalled to SOLIDWORKS' STA UI thread.

### 3. Geometry export

**[V]**
- **`IBody2.GetTessellation(object FaceList)` returns `ITessellation`.** Set these before calling `Tessellate()`:
  - `MatchType`: `swTesselationMatchFacetTopology`=0, "matching facet vertices across a common edge".
  - `NeedVertexNormal`, `NeedVertexParams`, `NeedFaceFacetMap`.
  - `ImprovedQuality`: true gives "higher-quality tessellation analysis data".
  - Tolerances: `CurveChordTolerance` (m), `CurveChordAngleTolerance` (rad), `SurfacePlaneTolerance`, `SurfacePlaneAngleTolerance`, `MaxFacetWidth`, `MinFacetWidth`.
- **Reading the tessellation:**
  - `GetFaceFacets(face)` gives the facets, `GetFacetFins(f)` gives 3 fins per facet, and `GetFinVertices(fin)` gives 2 vertices per fin.
  - `GetVertexPoint`, `GetVertexNormal` and `GetVertexParams` (17 doubles, starting with u and v).
  - Official example: "Tessellate a Body (C#)".
- **`IFace2.GetTessTriangles(bool)` / `GetTessNorms()` are display data.**
  - They are single precision.
  - Density follows the image quality setting (`SetTessellationQuality(0–106)`).
  - The help says they are not "a tessellation that can be used… by a machining application".
- **Exact normals:**
  - `IFace2.GetSurface()`, then `ISurface.EvaluateAtPoint(x,y,z)`. It returns the normal, two principal directions and the curvatures k1, k2.
  - Alternative: `Evaluate(u, v, 0, 0)` returns the point, then the normal.
  - Negate when `IFace2.FaceInSurfaceSense()` is true, as the official example does.
  - `IFace2.Normal` works only on planar faces.
- **Boundary curves:**
  1. `GetLoops()` → `ILoop2.IsOuter()` and `GetCoEdges()` → `ICoEdge.GetEdge()` and `GetSense()`.
  2. `IEdge.GetCurve()` and `GetCurveParams3()`.
  3. `ICurve.GetTessPts(double ChordTol, double LengthTol, object Start, object End)`.
  - Free edges of a surface body: `GetTwoAdjacentFaces2()` returns one null.
  - A sketch blank: `ISketchRegion.GetFirstLoop()`, or turn the sketch into a surface with `InsertPlanarRefSurface()` after selecting the boundary with Mark 1.
- **Units and transforms:**
  - The API always uses metres and radians.
  - In assemblies, `IComponent2.Transform2.ArrayData` holds 9 rotation values, then 3 translation, 1 scale and 3 unused.

**[J]**
- Tessellate each role body with `ImprovedQuality=true`, `MatchType=0` and explicit tolerances. Use `MaxFacetWidth` to control contact resolution.
- Replace each vertex normal with the sense-corrected `EvaluateAtPoint` normal. Cross-check it against `GetVertexNormal`, and fall back to that at singular points such as a cone apex.
- Duplicate vertices per face, because normals jump at sharp edges, and add a weld map so the mesh can still be treated as watertight.
- Write binary f64 arrays plus a JSON description. Optionally export B-spline data (`GetBSurfParams3`) so the Rust side can evaluate surfaces exactly and morph them for compensation.

**[T]**
- Whether the tolerances are honoured when `ImprovedQuality` is true.
- Whether vertex IDs are shared between faces.
- Whether faces picked in an assembly come back in component or assembly coordinates.
- The cost of COM calls: roughly 10 per vertex.

### 4. Showing custom graphics in SOLIDWORKS

**[V]**
- **No API creates a mesh or graphics body from your own triangle arrays.**
  - `IModeler` has no mesh methods, and `IMeshBody`/`IGraphicsBody` exist only for imported meshes.
  - Temporary bodies (`Display3(object Component, int Color, int Option)`) take one colour per body.
- **Imported 3MF keeps vertex colours.** A 3MF imported as a graphics body keeps "per-vertex coloring", and VRML also supports colour per vertex ([2026 import options](https://help.solidworks.com/2026/English/SolidWorks/sldworks/HIDD_OPTIONS_IMPORT_VRML.htm)).
- **Colorizer:** implement [`ISwColorContour1`](https://help.solidworks.com/2026/english/api/swpublishedapi/SolidWorks.Interop.swpublished~SolidWorks.Interop.swpublished.ISwColorContour1.html).
  - Members: `int Color(double)`, `bool NeedsUpdate()`, `int Value(object face, float vx,vy,vz, float nx,ny,nz, out double)`, `string DisplayString(double)`.
  - Install it with `IModelDocExtension.InstallModelColorizer(object)`.
  - It appears under View > Display > Curvature, and SOLIDWORKS calls `Value` for every display vertex ([C# example](https://help.solidworks.com/2026/english/api/sldworksapi/Custom_Colorize_a_Model_Example_CSharp.htm)).
- **OpenGL hooks:** the `ModelView` events `BufferSwapNotify`, `RenderLayer0Notify` and `GraphicsRenderPostNotify` (no depth buffer) are still documented in 2026.
  - A developer reports `BufferSwapNotify` working from an add-in ([CADmunity](https://forum.cadmunity.com/t/opengl-in-standalone-app/2684)).
- **InsertScene** only applies a RealView scene, so it doesn't help.
- **Native windows:** making an external process's window a child of a SOLIDWORKS window means juggling chainsaws ([Raymond Chen](https://devblogs.microsoft.com/oldnewthing/20130412-00/?p=4683)).

**[J], in order of preference:**
1. Show full results in the Rust viewer's own window.
2. Write the sprung-back shape as a 3MF with per-vertex deviation colours and import it as a graphics body (§5). This is easy at 50k triangles and stays in the part.
3. Use the colorizer to paint deviation onto the CAD faces. Use a fast nearest-point lookup, and have `NeedsUpdate` return false when nothing changed.
4. Later: an in-process Rust/wgpu DLL drawing into a panel in the task pane or model-view tab.
   - Pass the panel handle to `create_surface_unsafe(SurfaceTargetUnsafe::RawHandle{…})`, giving both the hwnd and the hinstance.
   - Load the Rust DLL with `LoadLibrary` and its full path before any P/Invoke.
   - Never build it with `panic="abort"`, and wrap every exported function in `catch_unwind`: any crash kills SOLIDWORKS.

Temporary bodies are unsuitable for 10k–50k coloured triangles.

**[T]**
- Whether drawing with OpenGL in the event hooks works when Enhanced Graphics Performance is on.

### 5. Importing a mesh back

**[V]**
- **Import steps** (following the official "Inspect Facets of Graphics and Mesh Bodies" example):
  1. `SetUserPreferenceIntegerValue(swImportStlVrmlModelType=208, swImportStlVrmlModelType_Graphics=0 / _Surface=1 / _Solid=2)`.
  2. Set `swImportStlVrmlUnits=210` (MM=0, METER=2). The translator does not convert units.
  3. For a mesh body instead of a graphics body: `SetUserPreferenceToggle(swVrmlStlImportAsPSMesh=679, true)`.
  4. `LoadFile2(path, "r")`.
- **Putting it into the CAD part:** `IPartDoc.InsertPart3(file, swInsertPartImportGraphicBodies=8388608, config)` inserts at the origin.
- **Mesh bodies:**
  - `IBody2.GetGraphicsBody()` / `GetMeshBody()`, then `GetFacets()`.
  - `ConvertToMeshBody(…, out int)` converts a normal body to a mesh.
  - `IMeshBody.SurfaceFromMesh(int SurfaceType, double FacetTolerance, double ExtendSurfaceSize, out int)` fits only planes, spheres, cylinders and cones.
- **Deviation tools:** I found no API.
  - ScanTo3D Deviation Analysis is user-interface only.
  - `ICompareGeometry.CompareGeometry3` compares volumes and faces, not deviation.

**[J]**
- Compute deviation and compensation in Rust.
- Rebuild compensated tools either way:
  - `IModeler.CreateBsplineSurface(Props, UKnots, VKnots, CtrlPtCoords)`, then `CreateTrimmedSheet4`, then `CreateFeatureFromBody3`.
  - Or import a STEP file written by the Rust program.
- Save the imported mesh as a `.sldprt` before calling `InsertPart3`.

**[T]**
- Whether the STL/VRML import settings also control 3MF import.

### 6. Measuring

**[V]**
- `CreateMeasure()`, then `Calculate(object Entities)` (null means the current selection).
  - Read `Distance`, `NormalDistance`, `Projection` (after `SetProjectionEntity`), `DeltaX/Y/Z` and `Angle`.
  - A value of -1 means the result is invalid.
- `IModelDoc2.ClosestDistance(o1, o2, out p1, out p2)` returns metres. It does not work on surface bodies.
- **Press direction sources:**
  - A planar face's `IFace2.Normal`.
  - An axis: `IRefAxis.GetRefAxisParams()`.
  - A plane: `IRefPlane.Transform`.
  - A coordinate system: `GetCoordinateSystemTransformByName(name)`.

**[J]**
- The student picks the press axis. Default to the blank's plane normal, pointing toward the punch.
- Compute punch travel and closing position in Rust from the exported meshes, and use `IMeasure` only for display.

### 7. Deployment

**[V]**
- **Registration needs admin.** The official method writes to HKLM ([xCAD deployment](https://xcad.xarial.com/extensions/deployment/), [sw.tips](https://www.sw.tips/en/minipdm-en/solidworks-addin-setup/)). No per-user (HKCU) add-in key is documented, and none exists on this machine.
- **Per-user COM has a limit.** Classes registered under `HKCU\Software\Classes` are ignored by processes running as administrator.
- **Loading by path:** `LoadAddIn(string)` returns `swLoadAddinError_e`.
- **Downloaded DLLs are blocked.** DLLs from the internet fail with error 0x80131515. Fix with `Unblock-File` ([west-wind](https://west-wind.com/wconnect/Weblog/ShowEntry.blog?id=942)).
- **Edition limits:**
  - SOLIDWORKS for Makers doesn't support third-party add-ins ([FAQ](https://www.3ds.com/store/faq/makers)).
  - The Connected edition saves only to the 3DEXPERIENCE platform.
- **How others distribute:**
  - CodeStack recommends MSI installers built with VS Installer Projects or WiX ([installer](https://www.codestack.net/solidworks-api/deployment/installer/)).
  - Xarial's free [CAD+](https://github.com/xarial/cad-plus) GitHub repository says nothing about how it is installed.

**[J]**
- Ship a per-machine WiX MSI. Generate the COM entries with `regasm /regfile` and add the HKLM AddIns key.
- Sign it if you can, to reduce SmartScreen warnings. Students who installed SOLIDWORKS themselves already had admin rights, and IT can push the same MSI to lab machines.
- Start the Rust program with `Process.Start(exe, "\"proj.json\"")`. Get results back through files or a named pipe.

**[T]**
- A route that needs no admin rights. Candidates:
  - Per-user COM plus `LoadAddIn` called from a macro.
  - An undocumented per-user AddIns key.
  - Failing those, a macro button or a standalone program.
