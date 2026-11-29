import { InjectionToken } from '@angular/core';

/** Response from the probe endpoint. */
export interface ProbeResult {
  app_version: string;
  server_version: string;
}

/** Error body returned by both transports. */
export interface ApiErrorPayload {
  code: string;
  message: string;
  sqlstate?: string;
  detail?: string;
  hint?: string;
  position?: number;
}

/**
 * Interface between UI features and the Rust core.
 *
 * The web shell uses HttpTransport. A Tauri transport can implement the same
 * interface without changing feature code.
 */
export interface DbmsTransport {
  probe(): Promise<ProbeResult>;
}

export const DBMS_TRANSPORT = new InjectionToken<DbmsTransport>('DBMS_TRANSPORT');
