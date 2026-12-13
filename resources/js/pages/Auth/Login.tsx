import { Form, usePage } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';

import { FieldError } from '../../components/FieldError';
import { Button } from '../../components/Button';
import { useServerMessage } from '../../i18n/serverMessages';
import type { SharedProps } from '../../types';

export default function Login() {
    const { status } = usePage<SharedProps>().props;
    const { t } = useTranslation();
    const serverMessage = useServerMessage();

    return (
        <main className="mx-auto flex min-h-screen max-w-sm flex-col justify-center gap-6 p-4 text-fg">
            <h1 className="font-fancy text-2xl font-semibold">{t('auth.title')}</h1>

            {/* E.g. after deleting the account. */}
            {status && (
                <p role="status" className="rounded bg-surface px-3 py-2 text-sm">
                    {serverMessage(status)}
                </p>
            )}

            <Form
                action="/login"
                method="post"
                resetOnError={['password']}
                disableWhileProcessing
                className="flex flex-col gap-4 inert:opacity-50"
            >
                {({ errors, processing }) => (
                    <>
                        <label className="flex flex-col gap-1">
                            <span className="text-sm font-medium">{t('auth.email')}</span>
                            <input
                                type="email"
                                name="email"
                                required
                                autoComplete="username"
                                className="rounded border border-border bg-surface-solid px-3 py-2"
                            />
                            <FieldError message={errors.email} />
                        </label>

                        <label className="flex flex-col gap-1">
                            <span className="text-sm font-medium">{t('auth.password')}</span>
                            <input
                                type="password"
                                name="password"
                                required
                                autoComplete="current-password"
                                className="rounded border border-border bg-surface-solid px-3 py-2"
                            />
                            <FieldError message={errors.password} />
                        </label>

                        <label className="flex items-center gap-2">
                            <input type="checkbox" name="remember" defaultChecked />
                            <span className="text-sm">{t('auth.remember')}</span>
                        </label>

                        <Button type="submit" disabled={processing}>
                            {t('auth.submit')}
                        </Button>
                    </>
                )}
            </Form>
        </main>
    );
}
