<!-- Auto-generated from osdk/ontology.mts + osdk/ontology.oac.kotoba. Do not hand-edit. -->
# com-junkawasaki/densha — Palantir OSDK & Kotoba OaC

- **Ontology RID**: `ri.ontology.main.ontology.com-junkawasaki-densha-v1`
- **Display Name**: Densha Framework Ontology
- **Verification State**: `hypothesis`
- **Canonical Interface**: `gov.DomainGovernedArtifact` (zero local interface duplication)
- **Canonical Parent Target**: `oac.SekaiShushuDomain`
- **Cross-Ontology Links (2)**: `denshaFrameworkToRepositoryAnchor` -> `gov.RepositoryAnchor`, `denshaFrameworkToCanonicalParent` -> `oac.SekaiShushuDomain`
- **Indexed Markdown Artifacts**: 4 (`osdk/docs-manifest.oac.kotoba`)

## Local ObjectTypes (6)
- `KotobaArtifact` (PK: `entityId`) — A Kotoba DSL file (page, route, layout, or UI component) within the Densha project tree.
- `RustModule` (PK: `entityId`) — A Rust source file or crate module within the Densha codebase.
- `BuildTarget` (PK: `entityId`) — A named build target (service or system) that produces a deployable Densha application.
- `TauriIntegration` (PK: `entityId`) — A Tauri desktop application configuration and its associated native Rust backend.
- `SchemaDefinition` (PK: `entityId`) — A JSON Schema file used to validate Kotoba DSL, API routes, or configuration structures.
- `ExampleProject` (PK: `entityId`) — A self-contained example project bundled within the Densha repository for demonstration purposes.
