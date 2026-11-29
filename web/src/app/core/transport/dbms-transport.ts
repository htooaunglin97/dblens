import { InjectionToken } from '@angular/core';

/** Response shape of the skeleton probe endpoint. */
export interface ProbeResult {
  app_version: string;
  server_version: string;
}

/** Stable error shape returned by every transport. */
export interface ApiErrorPayload {
  code: string;
  message: string;
  sqlstate?: string;
  detail?: string;
  hint?: string;
  position?: number;
}

/**
 * The single seam between Angular features and the Rust core.
 *
 * `HttpTransport` is used by the local web shell today; `TauriTransport` will
 * implement the same interface in a later slice. Feature components must never
 * branch on platform.
 */
export interface DbmsTransport {
  probe(): Promise<ProbeResult>;
}

export const DBMS_TRANSPORT = new InjectionToken<DbmsTransport>('DBMS_TRANSPORT');
