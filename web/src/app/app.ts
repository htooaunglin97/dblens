import { Component, inject, signal } from '@angular/core';
import { JsonPipe } from '@angular/common';

import { DBMS_TRANSPORT, ProbeResult } from './core/transport/dbms-transport';

@Component({
  imports: [JsonPipe],
  selector: 'app-root',
  styleUrl: './app.scss',
  templateUrl: './app.html',
})
export class App {
  private readonly transport = inject(DBMS_TRANSPORT);

  protected readonly loading = signal(false);
  protected readonly error = signal<string | null>(null);
  protected readonly result = signal<ProbeResult | null>(null);

  protected async probe(): Promise<void> {
    this.loading.set(true);
    this.error.set(null);
    try {
      this.result.set(await this.transport.probe());
    } catch (error) {
      this.error.set(error instanceof Error ? error.message : 'Probe failed');
    } finally {
      this.loading.set(false);
    }
  }
}
