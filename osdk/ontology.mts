import {
  type InterfaceType,
  type ObjectType,
  OntologyEntityTypeEnum,
  defineCreateObjectAction,
  defineLink,
  defineObject,
  importOntologyEntity,
  importSharedPropertyType,
} from "@osdk/maker";

const str = () => ({ type: "string" as const });
const int = () => ({ type: "integer" as const });
const dbl = () => ({ type: "double" as const });
const bool = () => ({ type: "boolean" as const });
const ts = () => ({ type: "timestamp" as const });

const oneOf = (values: readonly string[]) => ({
  type: "oneOf" as const,
  oneOf: values.map((value) => ({
    label: value,
    value: { type: "string" as const, string: value },
  })),
});

const reqStr = () => ({ customParameterType: "string" as const, required: true });
const reqInt = () => ({ customParameterType: "integer" as const, required: true });
const reqDbl = () => ({ customParameterType: "double" as const, required: true });
const reqBool = () => ({ customParameterType: "boolean" as const, required: true });
const reqTs = () => ({ customParameterType: "timestamp" as const, required: true });
const reqChoice = (values: readonly string[]) => ({
  customParameterType: "string" as const,
  required: true,
  allowedValues: oneOf(values),
});

// Canonical SharedPropertyTypes imported from com-junkawasaki/west-manifest governance-core (zero local duplication)
export const sptValidationDigest = importSharedPropertyType({
  apiName: "validationDigest",
  packageName: "gov",
  typeHint: "string",
});
export const sptExecutionMode = importSharedPropertyType({
  apiName: "executionMode",
  packageName: "gov",
  typeHint: "string",
});
export const sptEgressPermitted = importSharedPropertyType({
  apiName: "egressPermitted",
  packageName: "gov",
  typeHint: "boolean",
});
export const sptGovernanceStatus = importSharedPropertyType({
  apiName: "governanceStatus",
  packageName: "gov",
  typeHint: "string",
});

// Canonical InterfaceType imported from west-manifest.governance-core
export const extDomainGovernedArtifact = {
  __type: OntologyEntityTypeEnum.INTERFACE_TYPE,
  apiName: "gov.DomainGovernedArtifact",
  displayMetadata: {
    displayName: "DomainGovernedArtifact",
    description: "Canonical governed artifact interface imported from west-manifest governance-core.",
  },
  status: { type: "active" as const },
  extendsInterfaces: [],
  links: [],
  propertiesV2: {
    "gov.validationDigest": { required: true, sharedPropertyType: sptValidationDigest },
    "gov.executionMode": { required: true, sharedPropertyType: sptExecutionMode },
    "gov.egressPermitted": { required: true, sharedPropertyType: sptEgressPermitted },
    "gov.governanceStatus": { required: true, sharedPropertyType: sptGovernanceStatus },
  },
  propertiesV3: {
    "gov.validationDigest": { required: true, sharedPropertyType: sptValidationDigest },
    "gov.executionMode": { required: true, sharedPropertyType: sptExecutionMode },
    "gov.egressPermitted": { required: true, sharedPropertyType: sptEgressPermitted },
    "gov.governanceStatus": { required: true, sharedPropertyType: sptGovernanceStatus },
  },
} as const;
importOntologyEntity(extDomainGovernedArtifact as unknown as Parameters<typeof importOntologyEntity>[0]);

// Canonical parent ObjectTypes imported for cross-ontology defineLink
export const extRepositoryAnchor = {
  __type: OntologyEntityTypeEnum.OBJECT_TYPE,
  apiName: "gov.RepositoryAnchor",
  displayName: "Repository Anchor",
  pluralDisplayName: "Repository Anchors",
  primaryKeyPropertyApiName: "repoId",
  titlePropertyApiName: "repoId",
  properties: [
    { apiName: "repoId", type: "string", displayName: "Repository ID" },
    { apiName: "org", type: "string", displayName: "Owned Organization" },
    { apiName: "verificationState", type: "string", displayName: "Verification State" },
  ],
} as const;
importOntologyEntity(extRepositoryAnchor as unknown as Parameters<typeof importOntologyEntity>[0]);

export const extCanonicalParent = {
  __type: OntologyEntityTypeEnum.OBJECT_TYPE,
  apiName: "oac.SekaiShushuDomain",
  displayName: "Sekai Shushu Domain",
  pluralDisplayName: "Sekai Shushu Domains",
  primaryKeyPropertyApiName: "domainId",
  titlePropertyApiName: "domainId",
  properties: [
    { apiName: "domainId", type: "string", displayName: "Canonical Parent ID" },
    { apiName: "canonicalCode", type: "string", displayName: "Canonical Code" },
  ],
} as const;
importOntologyEntity(extCanonicalParent as unknown as Parameters<typeof importOntologyEntity>[0]);

const interfaceMapping = [
  {
    implements: extDomainGovernedArtifact as unknown as InterfaceType,
    propertyMapping: [
      { interfaceProperty: "gov.validationDigest", mapsTo: "validationDigest" },
      { interfaceProperty: "gov.executionMode", mapsTo: "executionMode" },
      { interfaceProperty: "gov.egressPermitted", mapsTo: "egressPermitted" },
      { interfaceProperty: "gov.governanceStatus", mapsTo: "governanceStatus" },
    ],
  },
];

export const objKotobaArtifact = defineObject({
  apiName: "KotobaArtifact",
  displayName: "Kotoba Artifact",
  pluralDisplayName: "Kotoba Artifacts",
  description: "A Kotoba DSL file (page, route, layout, or UI component) within the Densha project tree.",
  primaryKeyPropertyApiName: "entityId",
  titlePropertyApiName: "entityId",
  implementsInterfaces: interfaceMapping,
  properties: {
    entityId: str(),
    filePath: str(),
    artifactKind: str(),
    lineCount: int(),
    lastModified: ts(),
    isCompiled: bool(),
    repositoryAnchorId: str(),
    canonicalTargetId: str(),
    ontologyVerificationState: str(),
    validationDigest: { type: "string" as const, sharedPropertyType: sptValidationDigest },
    executionMode: { type: "string" as const, sharedPropertyType: sptExecutionMode },
    egressPermitted: { type: "boolean" as const, sharedPropertyType: sptEgressPermitted },
    governanceStatus: { type: "string" as const, sharedPropertyType: sptGovernanceStatus },
    createdAt: ts(),
    updatedAt: ts(),
  },
});

export const objRustModule = defineObject({
  apiName: "RustModule",
  displayName: "Rust Module",
  pluralDisplayName: "Rust Modules",
  description: "A Rust source file or crate module within the Densha codebase.",
  primaryKeyPropertyApiName: "entityId",
  titlePropertyApiName: "entityId",
  implementsInterfaces: interfaceMapping,
  properties: {
    entityId: str(),
    filePath: str(),
    moduleName: str(),
    lineCount: int(),
    lastModified: ts(),
    compilesClean: bool(),
    repositoryAnchorId: str(),
    canonicalTargetId: str(),
    ontologyVerificationState: str(),
    validationDigest: { type: "string" as const, sharedPropertyType: sptValidationDigest },
    executionMode: { type: "string" as const, sharedPropertyType: sptExecutionMode },
    egressPermitted: { type: "boolean" as const, sharedPropertyType: sptEgressPermitted },
    governanceStatus: { type: "string" as const, sharedPropertyType: sptGovernanceStatus },
    createdAt: ts(),
    updatedAt: ts(),
  },
});

export const objBuildTarget = defineObject({
  apiName: "BuildTarget",
  displayName: "Build Target",
  pluralDisplayName: "Build Targets",
  description: "A named build target (service or system) that produces a deployable Densha application.",
  primaryKeyPropertyApiName: "entityId",
  titlePropertyApiName: "entityId",
  implementsInterfaces: interfaceMapping,
  properties: {
    entityId: str(),
    targetName: str(),
    binaryName: str(),
    buildTimestamp: ts(),
    buildDurationSeconds: dbl(),
    isCurrent: bool(),
    repositoryAnchorId: str(),
    canonicalTargetId: str(),
    ontologyVerificationState: str(),
    validationDigest: { type: "string" as const, sharedPropertyType: sptValidationDigest },
    executionMode: { type: "string" as const, sharedPropertyType: sptExecutionMode },
    egressPermitted: { type: "boolean" as const, sharedPropertyType: sptEgressPermitted },
    governanceStatus: { type: "string" as const, sharedPropertyType: sptGovernanceStatus },
    createdAt: ts(),
    updatedAt: ts(),
  },
});

export const objTauriIntegration = defineObject({
  apiName: "TauriIntegration",
  displayName: "Tauri Integration",
  pluralDisplayName: "Tauri Integrations",
  description: "A Tauri desktop application configuration and its associated native Rust backend.",
  primaryKeyPropertyApiName: "entityId",
  titlePropertyApiName: "entityId",
  implementsInterfaces: interfaceMapping,
  properties: {
    entityId: str(),
    appName: str(),
    tauriVersion: str(),
    supportedPlatforms: str(),
    lastBuildTimestamp: ts(),
    isDesktopReady: bool(),
    repositoryAnchorId: str(),
    canonicalTargetId: str(),
    ontologyVerificationState: str(),
    validationDigest: { type: "string" as const, sharedPropertyType: sptValidationDigest },
    executionMode: { type: "string" as const, sharedPropertyType: sptExecutionMode },
    egressPermitted: { type: "boolean" as const, sharedPropertyType: sptEgressPermitted },
    governanceStatus: { type: "string" as const, sharedPropertyType: sptGovernanceStatus },
    createdAt: ts(),
    updatedAt: ts(),
  },
});

export const objSchemaDefinition = defineObject({
  apiName: "SchemaDefinition",
  displayName: "Schema Definition",
  pluralDisplayName: "Schema Definitions",
  description: "A JSON Schema file used to validate Kotoba DSL, API routes, or configuration structures.",
  primaryKeyPropertyApiName: "entityId",
  titlePropertyApiName: "entityId",
  implementsInterfaces: interfaceMapping,
  properties: {
    entityId: str(),
    schemaName: str(),
    filePath: str(),
    propertyCount: int(),
    lastModified: ts(),
    isValid: bool(),
    repositoryAnchorId: str(),
    canonicalTargetId: str(),
    ontologyVerificationState: str(),
    validationDigest: { type: "string" as const, sharedPropertyType: sptValidationDigest },
    executionMode: { type: "string" as const, sharedPropertyType: sptExecutionMode },
    egressPermitted: { type: "boolean" as const, sharedPropertyType: sptEgressPermitted },
    governanceStatus: { type: "string" as const, sharedPropertyType: sptGovernanceStatus },
    createdAt: ts(),
    updatedAt: ts(),
  },
});

export const objExampleProject = defineObject({
  apiName: "ExampleProject",
  displayName: "Example Project",
  pluralDisplayName: "Example Projects",
  description: "A self-contained example project bundled within the Densha repository for demonstration purposes.",
  primaryKeyPropertyApiName: "entityId",
  titlePropertyApiName: "entityId",
  implementsInterfaces: interfaceMapping,
  properties: {
    entityId: str(),
    exampleName: str(),
    description: str(),
    fileCount: int(),
    lastUpdated: ts(),
    isRunnable: bool(),
    repositoryAnchorId: str(),
    canonicalTargetId: str(),
    ontologyVerificationState: str(),
    validationDigest: { type: "string" as const, sharedPropertyType: sptValidationDigest },
    executionMode: { type: "string" as const, sharedPropertyType: sptExecutionMode },
    egressPermitted: { type: "boolean" as const, sharedPropertyType: sptEgressPermitted },
    governanceStatus: { type: "string" as const, sharedPropertyType: sptGovernanceStatus },
    createdAt: ts(),
    updatedAt: ts(),
  },
});

export const linkKotobaArtifactBelongsToProject = defineLink({
  apiName: "kotobaArtifactBelongsToProject",
  one: {
    object: objKotobaArtifact,
    metadata: {
      apiName: "artifacts",
      displayName: "artifacts",
      pluralDisplayName: "artifacts",
      visibility: "NORMAL",
    },
  },
  toMany: {
    object: objBuildTarget,
    metadata: {
      apiName: "buildTarget",
      displayName: "buildTarget",
      pluralDisplayName: "buildTarget",
      visibility: "NORMAL",
    },
  },
  manyForeignKeyProperty: "entityId",
});

export const linkRustModuleSupportsTarget = defineLink({
  apiName: "rustModuleSupportsTarget",
  one: {
    object: objRustModule,
    metadata: {
      apiName: "modules",
      displayName: "modules",
      pluralDisplayName: "modules",
      visibility: "NORMAL",
    },
  },
  toMany: {
    object: objBuildTarget,
    metadata: {
      apiName: "buildTargetRef2",
      displayName: "buildTargetRef2",
      pluralDisplayName: "buildTargetRef2",
      visibility: "NORMAL",
    },
  },
  manyForeignKeyProperty: "entityId",
});

export const linkTauriIntegrationUsesModule = defineLink({
  apiName: "tauriIntegrationUsesModule",
  one: {
    object: objTauriIntegration,
    metadata: {
      apiName: "integrations",
      displayName: "integrations",
      pluralDisplayName: "integrations",
      visibility: "NORMAL",
    },
  },
  toMany: {
    object: objRustModule,
    metadata: {
      apiName: "rustModule",
      displayName: "rustModule",
      pluralDisplayName: "rustModule",
      visibility: "NORMAL",
    },
  },
  manyForeignKeyProperty: "entityId",
});

export const linkSchemaDefinitionValidatesArtifact = defineLink({
  apiName: "schemaDefinitionValidatesArtifact",
  one: {
    object: objSchemaDefinition,
    metadata: {
      apiName: "definitions",
      displayName: "definitions",
      pluralDisplayName: "definitions",
      visibility: "NORMAL",
    },
  },
  toMany: {
    object: objKotobaArtifact,
    metadata: {
      apiName: "kotobaArtifact",
      displayName: "kotobaArtifact",
      pluralDisplayName: "kotobaArtifact",
      visibility: "NORMAL",
    },
  },
  manyForeignKeyProperty: "entityId",
});

export const linkExampleProjectContainsArtifact = defineLink({
  apiName: "exampleProjectContainsArtifact",
  one: {
    object: objExampleProject,
    metadata: {
      apiName: "examples",
      displayName: "examples",
      pluralDisplayName: "examples",
      visibility: "NORMAL",
    },
  },
  toMany: {
    object: objKotobaArtifact,
    metadata: {
      apiName: "kotobaArtifactRef5",
      displayName: "kotobaArtifactRef5",
      pluralDisplayName: "kotobaArtifactRef5",
      visibility: "NORMAL",
    },
  },
  manyForeignKeyProperty: "entityId",
});

export const linkToRepositoryAnchor = defineLink({
  apiName: "denshaFrameworkToRepositoryAnchor",
  one: {
    object: extRepositoryAnchor as unknown as ObjectType,
    metadata: {
      apiName: "denshaFrameworkGovernedRecords",
      displayName: "denshaFrameworkGovernedRecords",
      pluralDisplayName: "denshaFrameworkGovernedRecords",
      visibility: "NORMAL",
    },
  },
  toMany: {
    object: objKotobaArtifact,
    metadata: {
      apiName: "repositoryAnchor",
      displayName: "repositoryAnchor",
      pluralDisplayName: "repositoryAnchor",
      visibility: "NORMAL",
    },
  },
  manyForeignKeyProperty: "repositoryAnchorId",
});

export const linkToCanonicalParent = defineLink({
  apiName: "denshaFrameworkToCanonicalParent",
  one: {
    object: extCanonicalParent as unknown as ObjectType,
    metadata: {
      apiName: "denshaFrameworkDomainItems",
      displayName: "denshaFrameworkDomainItems",
      pluralDisplayName: "denshaFrameworkDomainItems",
      visibility: "NORMAL",
    },
  },
  toMany: {
    object: objKotobaArtifact,
    metadata: {
      apiName: "canonicalDomain",
      displayName: "canonicalDomain",
      pluralDisplayName: "canonicalDomain",
      visibility: "NORMAL",
    },
  },
  manyForeignKeyProperty: "canonicalTargetId",
});

export const actionCompileKotobaArtifact = defineCreateObjectAction({
  objectType: objKotobaArtifact,
  apiName: "compile-kotoba-artifact",
  displayName: "Compile Kotoba Artifact",
  description: "Trigger compilation of a Kotoba DSL artifact and update its isCompiled status.",
  status: "active",
  parameterConfiguration: {
    entityId: reqStr(),
    filePath: reqStr(),
    artifactKind: reqStr(),
    lineCount: reqInt(),
    egressPermitted: reqBool(),
    executionMode: reqChoice(["VALIDATE_ONLY", "VALIDATE_AND_EXECUTE"]),
    validationDigest: reqStr(),
    governanceStatus: reqChoice(["admitted", "passed", "recorded", "blocked"]),
    createdAt: reqTs(),
  },
});

export const actionRunCargoCheck = defineCreateObjectAction({
  objectType: objRustModule,
  apiName: "run-cargo-check",
  displayName: "Run Cargo Check",
  description: "Execute cargo check on the module and update the compilesClean flag.",
  status: "active",
  parameterConfiguration: {
    entityId: reqStr(),
    filePath: reqStr(),
    moduleName: reqStr(),
    lineCount: reqInt(),
    egressPermitted: reqBool(),
    executionMode: reqChoice(["VALIDATE_ONLY", "VALIDATE_AND_EXECUTE"]),
    validationDigest: reqStr(),
    governanceStatus: reqChoice(["admitted", "passed", "recorded", "blocked"]),
    createdAt: reqTs(),
  },
});

export const actionBuildTargetBinary = defineCreateObjectAction({
  objectType: objBuildTarget,
  apiName: "build-target-binary",
  displayName: "Build Target Binary",
  description: "Invoke the Densha build command for the specified target and record build metrics.",
  status: "active",
  parameterConfiguration: {
    entityId: reqStr(),
    targetName: reqStr(),
    binaryName: reqStr(),
    buildTimestamp: reqTs(),
    egressPermitted: reqBool(),
    executionMode: reqChoice(["VALIDATE_ONLY", "VALIDATE_AND_EXECUTE"]),
    validationDigest: reqStr(),
    governanceStatus: reqChoice(["admitted", "passed", "recorded", "blocked"]),
    createdAt: reqTs(),
  },
});

export const actionValidateDesktopBundle = defineCreateObjectAction({
  objectType: objTauriIntegration,
  apiName: "validate-desktop-bundle",
  displayName: "Validate Desktop Bundle",
  description: "Run Tauri validation checks and update the isDesktopReady flag.",
  status: "active",
  parameterConfiguration: {
    entityId: reqStr(),
    appName: reqStr(),
    tauriVersion: reqStr(),
    supportedPlatforms: reqStr(),
    egressPermitted: reqBool(),
    executionMode: reqChoice(["VALIDATE_ONLY", "VALIDATE_AND_EXECUTE"]),
    validationDigest: reqStr(),
    governanceStatus: reqChoice(["admitted", "passed", "recorded", "blocked"]),
    createdAt: reqTs(),
  },
});

export const actionRefreshExampleStatus = defineCreateObjectAction({
  objectType: objExampleProject,
  apiName: "refresh-example-status",
  displayName: "Refresh Example Status",
  description: "Re-evaluate whether the example project is runnable against current framework version.",
  status: "active",
  parameterConfiguration: {
    entityId: reqStr(),
    exampleName: reqStr(),
    description: reqStr(),
    fileCount: reqInt(),
    egressPermitted: reqBool(),
    executionMode: reqChoice(["VALIDATE_ONLY", "VALIDATE_AND_EXECUTE"]),
    validationDigest: reqStr(),
    governanceStatus: reqChoice(["admitted", "passed", "recorded", "blocked"]),
    createdAt: reqTs(),
  },
});
