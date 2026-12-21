// Postman-compatible script execution engine and assertion runner.

import type { HttpResponse, KeyValue, TestResult } from "#lib/types";

export interface ScriptContext {
  environment: Record<string, string>;
  request: {
    url: string;
    method: string;
    headers: KeyValue[];
    body: string;
  };
  response?: HttpResponse | null;
}

export interface RequestUpdates {
  body?: string;
  url?: string;
}

export interface ScriptExecutionOutput {
  success: boolean;
  testResults: TestResult[];
  environmentUpdates: Record<string, string>;
  requestUpdates?: RequestUpdates;
  logs: string[];
  error?: string;
}

export function scriptFailure(error: string): ScriptExecutionOutput {
  return { success: false, error, testResults: [], environmentUpdates: {}, logs: [] };
}
