export const REPO_FULL_NAME = "com-junkawasaki/densha" as const;
export const ONTOLOGY_RID = "ri.ontology.main.ontology.com-junkawasaki-densha-v1" as const;
export const ONTOLOGY_NAMESPACE = "com.junkawasaki.denshaframework" as const;
export const ONTOLOGY_API_NAME = "comJunkawasakiDensha" as const;
export const ONTOLOGY_DISPLAY_NAME = "Densha Framework Ontology" as const;
export const ONTOLOGY_SUMMARY = "Ontology for the Densha web framework covering Kotoba DSL artifacts, Rust source modules, build targets, and Tauri desktop integration." as const;
export const INTERFACE_API_NAME = "gov.DomainGovernedArtifact" as const;
export const CROSS_ONTOLOGY_MODE = true as const;
export const ONTOLOGY_VERIFICATION_STATE = "hypothesis" as const;
export const CANONICAL_PARENT_OBJECT = "oac.SekaiShushuDomain" as const;
export const CANONICAL_PARENT_INTERFACE = "gov.DomainGovernedArtifact" as const;
export const IMPORTED_ONTOLOGY_REFS = ["west-manifest.governance-core (gov.DomainGovernedArtifact, gov.RepositoryAnchor)","itonami.oac.keisan.shushu (oac.SekaiShushuDomain)"] as const;
export const CROSS_ONTOLOGY_LINKS = [
  {
    "apiName": "denshaFrameworkToRepositoryAnchor",
    "fromObject": "KotobaArtifact",
    "targetObject": "gov.RepositoryAnchor",
    "targetOntology": "west-manifest.governance-core",
    "foreignKey": "repositoryAnchorId"
  },
  {
    "apiName": "denshaFrameworkToCanonicalParent",
    "fromObject": "KotobaArtifact",
    "targetObject": "oac.SekaiShushuDomain",
    "targetOntology": "itonami.oac.keisan.shushu",
    "foreignKey": "canonicalTargetId"
  }
] as const;
export const MD_DOCS_INDEXED = 4 as const;
export const SDK_PACKAGE_NAME = "@itonami/densha-framework-osdk/1" as const;
export const GREEN_CROSS_ADR = "ADR-2608130100" as const;
export const CREDENTIAL_CARDS_ADR = "ADR-0093" as const;
export const RESERVED_YATAVERSE_PORT = 8788 as const;

export const EXECUTION_MODES = ["VALIDATE_ONLY", "VALIDATE_AND_EXECUTE"] as const;
export type ExecutionMode = (typeof EXECUTION_MODES)[number];

export const GOVERNANCE_STATUSES = ["admitted", "passed", "recorded", "blocked"] as const;
export type GovernanceStatus = (typeof GOVERNANCE_STATUSES)[number];

export const OBJECT_TYPE_PRIMARY_KEYS = {
  "KotobaArtifact": "entityId",
  "RustModule": "entityId",
  "BuildTarget": "entityId",
  "TauriIntegration": "entityId",
  "SchemaDefinition": "entityId",
  "ExampleProject": "entityId"
} as const;
export const ACTION_BINDINGS = {
  "compile-kotoba-artifact": {
    "objectType": "KotobaArtifact",
    "primaryKey": "entityId"
  },
  "run-cargo-check": {
    "objectType": "RustModule",
    "primaryKey": "entityId"
  },
  "build-target-binary": {
    "objectType": "BuildTarget",
    "primaryKey": "entityId"
  },
  "validate-desktop-bundle": {
    "objectType": "TauriIntegration",
    "primaryKey": "entityId"
  },
  "refresh-example-status": {
    "objectType": "ExampleProject",
    "primaryKey": "entityId"
  }
} as const;
export type ActionApiName = keyof typeof ACTION_BINDINGS;
