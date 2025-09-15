// Shared types for Kodus Runtime
export interface BaseEntity {
  id: string;
  createdAt: Date;
  updatedAt: Date;
}

export interface Event extends BaseEntity {
  source: string;
  payload: any;
  metadata: Record<string, any>;
}

export interface Workflow extends BaseEntity {
  name: string;
  description?: string;
  steps: WorkflowStep[];
  enabled: boolean;
}

export interface WorkflowStep {
  id: string;
  name: string;
  type: 'action' | 'condition' | 'delay';
  config: Record<string, any>;
}
