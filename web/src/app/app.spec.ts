import { TestBed } from '@angular/core/testing';
import { App } from './app';
import { DBMS_TRANSPORT, DbmsTransport } from './core/transport/dbms-transport';

const fakeTransport: DbmsTransport = {
  probe: async () => ({
    app_version: '0.1.0',
    server_version: 'PostgreSQL 18.0',
  }),
};

describe('App', () => {
  beforeEach(async () => {
    await TestBed.configureTestingModule({
      imports: [App],
      providers: [{ provide: DBMS_TRANSPORT, useValue: fakeTransport }],
    }).compileComponents();
  });

  it('creates the app', () => {
    const fixture = TestBed.createComponent(App);
    expect(fixture.componentInstance).toBeTruthy();
  });

  it('renders the product heading', async () => {
    const fixture = TestBed.createComponent(App);
    await fixture.whenStable();
    const compiled = fixture.nativeElement as HTMLElement;
    expect(compiled.querySelector('h1')?.textContent).toContain('PgLens');
  });

  it('renders the probe result after clicking the button', async () => {
    const fixture = TestBed.createComponent(App);
    const button = fixture.nativeElement.querySelector('button') as HTMLButtonElement;

    button.click();
    await fixture.whenStable();
    fixture.detectChanges();

    const text = fixture.nativeElement.textContent as string;
    expect(text).toContain('PostgreSQL 18.0');
  });
});
