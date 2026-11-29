import { Injectable, inject } from '@angular/core';
import { HttpClient } from '@angular/common/http';
import { firstValueFrom } from 'rxjs';
import { DbmsTransport, ProbeResult } from './dbms-transport';

/**
 * Reads the startup bearer token from the URL fragment.
 *
 * Fragments are never sent to a server, so the token stays out of request
 * lines and access logs. It is stripped from the address bar immediately and
 * held in memory only — never `localStorage`, never a cookie.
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
