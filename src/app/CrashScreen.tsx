import { Component, type ErrorInfo, type ReactNode } from 'react';

import { Button } from '@/components/ui';
import { t } from '@/lib/i18n';
import { api } from '@/lib/ipc';

/** What the window shows when the interface itself cannot be drawn. */
export function CrashScreen({ error }: { error: unknown }) {
  return (
    <div
      role="alert"
      className="flex h-screen flex-col items-center justify-center gap-4 bg-background p-8 text-center text-foreground"
    >
      <h1 className="text-lg font-semibold">{t('GitStudio could not show this screen')}</h1>
      <p className="max-w-xl text-muted-foreground">
        {t(
          'Your repositories are not affected. Reload to carry on; if it happens again, please report it from Help.',
        )}
      </p>
      <pre className="max-h-40 max-w-xl overflow-auto rounded-md border border-border bg-surface-muted p-3 text-left text-xs whitespace-pre-wrap select-text">
        {String(error)}
      </pre>
      <Button variant="primary" onClick={() => window.location.reload()}>
        {t('Reload GitStudio')}
      </Button>
    </div>
  );
}

/** Without a boundary React removes everything on a render error, leaving a blank window. */
export class CrashBoundary extends Component<{ children: ReactNode }, { error: unknown }> {
  state: { error: unknown } = { error: null };

  static getDerivedStateFromError(error: unknown) {
    return { error: error ?? new Error('unknown') };
  }

  componentDidCatch(error: unknown, info: ErrorInfo) {
    const stack = error instanceof Error ? error.stack : undefined;
    const detail = [String(error), info.componentStack, stack].filter(Boolean).join('\n');
    api.logCrash('interface', detail).catch(() => {});
  }

  render() {
    return this.state.error === null ? (
      this.props.children
    ) : (
      <CrashScreen error={this.state.error} />
    );
  }
}
