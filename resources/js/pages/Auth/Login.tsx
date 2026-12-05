import { Form } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';

import { useServerMessage } from '../../i18n/serverMessages';

export default function Login() {
    const { t } = useTranslation();
    const serverMessage = useServerMessage();

    return (
        <main className="mx-auto flex min-h-screen max-w-sm flex-col justify-center gap-6 p-4 text-fg">
            <h1 className="font-fancy text-2xl font-semibold">{t('auth.title')}</h1>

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
                            {errors.email && <span className="text-sm text-danger">{serverMessage(errors.email)}</span>}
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
                            {errors.password && (
                                <span className="text-sm text-danger">{serverMessage(errors.password)}</span>
                            )}
                        </label>

                        <label className="flex items-center gap-2">
                            <input type="checkbox" name="remember" defaultChecked />
                            <span className="text-sm">{t('auth.remember')}</span>
                        </label>

                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded bg-accent px-4 py-2 font-medium text-accent-fg disabled:opacity-50"
                        >
                            {t('auth.submit')}
                        </button>
                    </>
                )}
            </Form>
        </main>
    );
}
