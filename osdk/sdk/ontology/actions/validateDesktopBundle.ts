import type {
  ActionDefinition,
  ActionMetadata,
  ActionParam,
  ActionReturnTypeForOptions,
  ApplyActionOptions,
  ApplyBatchActionOptions,
} from '@osdk/client';
import { $osdkMetadata } from '../../OntologyMetadata.js';

export namespace validateDesktopBundle {
  // Represents the definition of the parameters for the action
  export type ParamsDefinition = {
    appName: {
      displayName: 'AppName';
      multiplicity: false;
      nullable: false;
      type: 'string';
    };
    canonicalTargetId: {
      displayName: 'CanonicalTargetId';
      multiplicity: false;
      nullable: true;
      type: 'string';
    };
    createdAt: {
      displayName: 'CreatedAt';
      multiplicity: false;
      nullable: false;
      type: 'timestamp';
    };
    egressPermitted: {
      displayName: 'EgressPermitted';
      multiplicity: false;
      nullable: false;
      type: 'boolean';
    };
    entityId: {
      displayName: 'EntityId';
      multiplicity: false;
      nullable: false;
      type: 'string';
    };
    executionMode: {
      displayName: 'ExecutionMode';
      multiplicity: false;
      nullable: false;
      type: 'string';
    };
    governanceStatus: {
      displayName: 'GovernanceStatus';
      multiplicity: false;
      nullable: false;
      type: 'string';
    };
    isDesktopReady: {
      displayName: 'IsDesktopReady';
      multiplicity: false;
      nullable: true;
      type: 'boolean';
    };
    lastBuildTimestamp: {
      displayName: 'LastBuildTimestamp';
      multiplicity: false;
      nullable: true;
      type: 'timestamp';
    };
    ontologyVerificationState: {
      displayName: 'OntologyVerificationState';
      multiplicity: false;
      nullable: true;
      type: 'string';
    };
    repositoryAnchorId: {
      displayName: 'RepositoryAnchorId';
      multiplicity: false;
      nullable: true;
      type: 'string';
    };
    supportedPlatforms: {
      displayName: 'SupportedPlatforms';
      multiplicity: false;
      nullable: false;
      type: 'string';
    };
    tauriVersion: {
      displayName: 'TauriVersion';
      multiplicity: false;
      nullable: false;
      type: 'string';
    };
    updatedAt: {
      displayName: 'UpdatedAt';
      multiplicity: false;
      nullable: true;
      type: 'timestamp';
    };
    validationDigest: {
      displayName: 'ValidationDigest';
      multiplicity: false;
      nullable: false;
      type: 'string';
    };
  };

  /**
   * Run Tauri validation checks and update the isDesktopReady flag.
   */
  export interface Params {
    readonly appName: ActionParam.PrimitiveType<'string'>;

    readonly canonicalTargetId?: ActionParam.PrimitiveType<'string'> | null;

    readonly createdAt: ActionParam.PrimitiveType<'timestamp'>;

    readonly egressPermitted: ActionParam.PrimitiveType<'boolean'>;

    readonly entityId: ActionParam.PrimitiveType<'string'>;

    readonly executionMode: ActionParam.PrimitiveType<'string'>;

    readonly governanceStatus: ActionParam.PrimitiveType<'string'>;

    readonly isDesktopReady?: ActionParam.PrimitiveType<'boolean'> | null;

    readonly lastBuildTimestamp?: ActionParam.PrimitiveType<'timestamp'> | null;

    readonly ontologyVerificationState?: ActionParam.PrimitiveType<'string'> | null;

    readonly repositoryAnchorId?: ActionParam.PrimitiveType<'string'> | null;

    readonly supportedPlatforms: ActionParam.PrimitiveType<'string'>;

    readonly tauriVersion: ActionParam.PrimitiveType<'string'>;

    readonly updatedAt?: ActionParam.PrimitiveType<'timestamp'> | null;

    readonly validationDigest: ActionParam.PrimitiveType<'string'>;
  }

  // Represents a fqn of the action
  export interface Signatures {
    /**
     * Run Tauri validation checks and update the isDesktopReady flag.
     */
    applyAction<OP extends ApplyActionOptions>(
      args: validateDesktopBundle.Params,
      options?: OP,
    ): Promise<ActionReturnTypeForOptions<OP>>;

    batchApplyAction<OP extends ApplyBatchActionOptions>(
      args: ReadonlyArray<validateDesktopBundle.Params>,
      options?: OP,
    ): Promise<ActionReturnTypeForOptions<OP>>;
  }
}

/**
 * Run Tauri validation checks and update the isDesktopReady flag.
 *
 * **Note on null values:** _For optional parameters, explicitly providing a null value instead of undefined
 * can change the behavior of the applied action. If prefills are configured, null prevents them
 * from being applied. If a parameter modifies an object's property, null will clear the data from
 * the object, whereas undefined would not modify that property._
 * @param {ActionParam.PrimitiveType<"string">} appName
 * @param {ActionParam.PrimitiveType<"string">} [canonicalTargetId]
 * @param {ActionParam.PrimitiveType<"timestamp">} createdAt
 * @param {ActionParam.PrimitiveType<"boolean">} egressPermitted
 * @param {ActionParam.PrimitiveType<"string">} entityId
 * @param {ActionParam.PrimitiveType<"string">} executionMode
 * @param {ActionParam.PrimitiveType<"string">} governanceStatus
 * @param {ActionParam.PrimitiveType<"boolean">} [isDesktopReady]
 * @param {ActionParam.PrimitiveType<"timestamp">} [lastBuildTimestamp]
 * @param {ActionParam.PrimitiveType<"string">} [ontologyVerificationState]
 * @param {ActionParam.PrimitiveType<"string">} [repositoryAnchorId]
 * @param {ActionParam.PrimitiveType<"string">} supportedPlatforms
 * @param {ActionParam.PrimitiveType<"string">} tauriVersion
 * @param {ActionParam.PrimitiveType<"timestamp">} [updatedAt]
 * @param {ActionParam.PrimitiveType<"string">} validationDigest
 */
export interface validateDesktopBundle extends ActionDefinition<validateDesktopBundle.Signatures> {
  __DefinitionMetadata?: {
    apiName: 'validateDesktopBundle';
    description: 'Run Tauri validation checks and update the isDesktopReady flag.';
    displayName: 'Validate Desktop Bundle';
    modifiedEntities: {
      TauriIntegration: {
        created: true;
        modified: false;
      };
    };
    parameters: validateDesktopBundle.ParamsDefinition;
    rid: 'ri.action.validate-desktop-bundle';
    status: 'ACTIVE';
    type: 'action';
    unsanitizedApiName: 'validate-desktop-bundle';

    signatures: validateDesktopBundle.Signatures;
  };
  apiName: 'validateDesktopBundle';
  type: 'action';
  unsanitizedApiName: 'validate-desktop-bundle';
  osdkMetadata: typeof $osdkMetadata;
}

export const validateDesktopBundle: validateDesktopBundle = {
  apiName: 'validateDesktopBundle',
  type: 'action',
  unsanitizedApiName: 'validate-desktop-bundle',
  osdkMetadata: $osdkMetadata,
};
