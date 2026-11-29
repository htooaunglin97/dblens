import { Injectable, inject } from '@angular/core';
import { HttpClient } from '@angular/common/http';
import { firstValueFrom } from 'rxjs';
import { DbmsTransport, ProbeResult } from './dbms-transport';

/**
 * Reads the token from the URL fragment printed by the server, then removes it
 * from the address bar. The value is kept in memory; fragments are not sent to
 * the server.
 */
export function takeTokenFromFragment(): string {
  const match = /(?:^|[#&])token=([^&]+)/.exec(window.location.hash);
  const token = match ? decodeURIComponent(match[1]) : '';
  if (token) {
    history.replaceState(null, '', window.location.pathname + window.location.search);
  }
  return token;
}

@Injectable({ providedIn: 'root' })
export class HttpTransport implements DbmsTransport {
  private readonly http = inject(HttpClient);
  private readonly token = takeTokenFromFragment();

  probe(): Promise<ProbeResult> {
    return firstValueFrom(
      this.http.get<ProbeResult>('/api/v1/probe', {
        headers: { Authorization: `Bearer ${this.token}` },
      }),
    );
  }
}
