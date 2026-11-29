import { ApplicationConfig, provideBrowserGlobalErrorListeners } from '@angular/core';
import { provideHttpClient } from '@angular/common/http';

import { DBMS_TRANSPORT } from './core/transport/dbms-transport';
import { HttpTransport } from './core/transport/http-transport';

export const appConfig: ApplicationConfig = {
  providers: [
    provideBrowserGlobalErrorListeners(),
    provideHttpClient(),
    { provide: DBMS_TRANSPORT, useExisting: HttpTransport },
  ],
};
