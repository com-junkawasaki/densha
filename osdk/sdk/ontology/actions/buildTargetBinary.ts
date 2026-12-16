import type {
  ActionDefinition,
  ActionMetadata,
  ActionParam,
  ActionReturnTypeForOptions,
  ApplyActionOptions,
  ApplyBatchActionOptions,
} from '@osdk/client';
import { $osdkMetadata } from '../../OntologyMetadata.js';

export namespace buildTargetBinary {
  // Represents the definition of the parameters for the action
  export type ParamsDefinition = {
    binaryName: {
      displayName: 'BinaryName';
      multiplicity: false;
      nullable: false;
      type: 'string';
    };
    buildDurationSeconds: {
      displayName: 'BuildDurationSeconds';
      multiplicity: false;
      nullable: true;
      type: 'double';
    };
    buildTimestamp: {
      displayName: 'BuildTimestamp';
      multiplicity: false;
      nullable: false;
      type: 'timestamp';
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
    isCurrent: {
      displayName: 'IsCurrent';
      multiplicity: false;
      nullable: true;
      type: 'boolean';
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
    targetName: {
      displayName: 'TargetName';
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
   * Invoke the Densha build command for the specified target and record build metrics.
   */
  export interface Params {
    readonly binaryName: ActionParam.PrimitiveType<'string'>;

    readonly buildDurationSeconds?: ActionParam.PrimitiveType<'double'> | null;

    readonly buildTimestamp: ActionParam.PrimitiveType<'timestamp'>;

    readonly canonicalTargetId?: ActionParam.PrimitiveType<'string'> | null;

    readonly createdAt: ActionParam.PrimitiveType<'timestamp'>;

    readonly egressPermitted: ActionParam.PrimitiveType<'boolean'>;

    readonly entityId: ActionParam.PrimitiveType<'string'>;

    readonly executionMode: ActionParam.PrimitiveType<'string'>;

    readonly governanceStatus: ActionParam.PrimitiveType<'string'>;

    readonly isCurrent?: ActionParam.PrimitiveType<'boolean'> | null;

    readonly ontologyVerificationState?: ActionParam.PrimitiveType<'string'> | null;

    readonly repositoryAnchorId?: ActionParam.PrimitiveType<'string'> | null;

    readonly targetName: ActionParam.PrimitiveType<'string'>;

    readonly updatedAt?: ActionParam.PrimitiveType<'timestamp'> | null;

    readonly validationDigest: ActionParam.PrimitiveType<'string'>;
  }

  // Represents a fqn of the action
  export interface Signatures {
    /**
     * Invoke the Densha build command for the specified target and record build metrics.
     */
    applyAction<OP extends ApplyActionOptions>(
      args: buildTargetBinary.Params,
      options?: OP,
    ): Promise<ActionReturnTypeForOptions<OP>>;

    batchApplyAction<OP extends ApplyBatchActionOptions>(
      args: ReadonlyArray<buildTargetBinary.Params>,
      options?: OP,
    ): Promise<ActionReturnTypeForOptions<OP>>;
  }
}

/**
 * Invoke the Densha build command for the specified target and record build metrics.
 *
 * **Note on null values:** _For optional parameters, explicitly providing a null value instead of undefined
 * can change the behavior of the applied action. If prefills are configured, null prevents them
 * from being applied. If a parameter modifies an object's property, null will clear the data from
 * the object, whereas undefined would not modify that property._
 * @param {ActionParam.PrimitiveType<"string">} binaryName
 * @param {ActionParam.PrimitiveType<"double">} [buildDurationSeconds]
 * @param {ActionParam.PrimitiveType<"timestamp">} buildTimestamp
 * @param {ActionParam.PrimitiveType<"string">} [canonicalTargetId]
 * @param {ActionParam.PrimitiveType<"timestamp">} createdAt
 * @param {ActionParam.PrimitiveType<"boolean">} egressPermitted
 * @param {ActionParam.PrimitiveType<"string">} entityId
 * @param {ActionParam.PrimitiveType<"string">} executionMode
 * @param {ActionParam.PrimitiveType<"string">} governanceStatus
 * @param {ActionParam.PrimitiveType<"boolean">} [isCurrent]
 * @param {ActionParam.PrimitiveType<"string">} [ontologyVerificationState]
 * @param {ActionParam.PrimitiveType<"string">} [repositoryAnchorId]
 * @param {ActionParam.PrimitiveType<"string">} targetName
 * @param {ActionParam.PrimitiveType<"timestamp">} [updatedAt]
 * @param {ActionParam.PrimitiveType<"string">} validationDigest
 */
export interface buildTargetBinary extends ActionDefinition<buildTargetBinary.Signatures> {
  __DefinitionMetadata?: {
    apiName: 'buildTargetBinary';
    description: 'Invoke the Densha build command for the specified target and record build metrics.';
    displayName: 'Build Target Binary';
    modifiedEntities: {
      BuildTarget: {
        created: true;
        modified: false;
      };
    };
    parameters: buildTargetBinary.ParamsDefinition;
    rid: 'ri.action.build-target-binary';
    status: 'ACTIVE';
    type: 'action';
    unsanitizedApiName: 'build-target-binary';

    signatures: buildTargetBinary.Signatures;
  };
  apiName: 'buildTargetBinary';
  type: 'action';
  unsanitizedApiName: 'build-target-binary';
  osdkMetadata: typeof $osdkMetadata;
}

export const buildTargetBinary: buildTargetBinary = {
  apiName: 'buildTargetBinary',
  type: 'action',
  unsanitizedApiName: 'build-target-binary',
  osdkMetadata: $osdkMetadata,
};
