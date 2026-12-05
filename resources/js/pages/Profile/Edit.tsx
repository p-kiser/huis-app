import { Form, Link, usePage } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

import { fieldClass, labelClass } from '../../components/Dialog';
import { useServerMessage } from '../../i18n/serverMessages';
import AppLayout from '../../layouts/AppLayout';
import { useOnline } from '../../lib/offline';
import type { SharedProps } from '../../types';

const sectionClass = 'flex flex-col gap-3 rounded-lg bg-surface p-4';
const buttonClass = 'self-end rounded bg-accent px-4 py-2 text-sm font-medium text-accent-fg disabled:opacity-50';

export default function Edit() {
    const { user, status } = usePage<SharedProps>().props;
    const online = useOnline();
    const { t } = useTranslation();
    const serverMessage = useServerMessage();

    if (!user) {
        return null;
    }

    return (
        <div className="flex flex-col gap-4">
            <div className="flex items-center gap-2">
                <Link
                    href="/"
                    aria-label={t('profile.back')}
                    title={t('profile.back')}
                    className="rounded p-1 hover:bg-surface-muted"
                >
                    <ArrowLeft className="size-5 rtl:rotate-180" aria-hidden />
                </Link>
                <h1 className="font-fancy text-xl font-semibold">{t('profile.title')}</h1>
            </div>

            {status && (
                <p role="status" className="rounded bg-surface px-3 py-2 text-sm">
                    {serverMessage(status)}
                </p>
            )}

            <Form action="/profile" method="put" disableWhileProcessing className={sectionClass}>
                {({ errors, processing }) => (
                    <fieldset disabled={!online} className="flex flex-col gap-3 disabled:opacity-50">
                        <h2 className="font-semibold">{t('profile.nameTitle')}</h2>
                        <label className={labelClass}>
                            {t('profile.name')}
                            <input
                                type="text"
                                name="name"
                                defaultValue={user.name}
                                required
                                maxLength={100}
                                autoComplete="name"
                                dir="auto"
                                className={fieldClass}
                            />
                        </label>
                        {errors.name && <p className="text-sm text-danger">{serverMessage(errors.name)}</p>}
                        <p className="text-sm text-muted">{t('profile.email', { email: user.email })}</p>
                        <button type="submit" disabled={processing} className={buttonClass}>
                            {t('actions.save')}
                        </button>
                    </fieldset>
                )}
            </Form>

            <Form
                action="/profile/password"
                method="put"
                // Never keep passwords in the fields, neither after an error nor after saving.
                resetOnError
                resetOnSuccess
                disableWhileProcessing
                className={sectionClass}
            >
                {({ errors, processing }) => (
                    <fieldset disabled={!online} className="flex flex-col gap-3 disabled:opacity-50">
                        <h2 className="font-semibold">{t('profile.passwordTitle')}</h2>
                        {/* Lets password managers save the new password for the right account. */}
                        <input
                            type="email"
                            name="username"
                            value={user.email}
                            autoComplete="username"
                            readOnly
                            hidden
                        />
                        <label className={labelClass}>
                            {t('profile.currentPassword')}
                            <input
                                type="password"
                                name="current_password"
                                required
                                autoComplete="current-password"
                                className={fieldClass}
                            />
                        </label>
                        {errors.current_password && (
                            <p className="text-sm text-danger">{serverMessage(errors.current_password)}</p>
                        )}
                        <label className={labelClass}>
                            {t('profile.newPassword')}
                            <input
                                type="password"
                                name="password"
                                required
                                minLength={8}
                                autoComplete="new-password"
                                className={fieldClass}
                            />
                        </label>
                        <label className={labelClass}>
                            {t('profile.confirmPassword')}
                            <input
                                type="password"
                                name="password_confirmation"
                                required
                                autoComplete="new-password"
                                className={fieldClass}
                            />
                        </label>
                        {errors.password && <p className="text-sm text-danger">{serverMessage(errors.password)}</p>}
                        <button type="submit" disabled={processing} className={buttonClass}>
                            {t('profile.changePassword')}
                        </button>
                    </fieldset>
                )}
            </Form>
        </div>
    );
}

Edit.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
