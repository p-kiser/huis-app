import { Link, usePage } from '@inertiajs/react';
import {
    Check,
    ChevronDown,
    LogOut,
    NotebookPen,
    Settings,
    ShoppingCart,
    UserRound,
    Wallet,
    WifiOff,
} from 'lucide-react';
import type { LucideIcon } from 'lucide-react';
import { useEffect, useRef } from 'react';
import type { MouseEvent, ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

import { languages, useLanguage } from '../i18n';
import { clearPageCaches, useOnline } from '../lib/offline';
import { themes, useTheme } from '../lib/theme';
import { useDismiss } from '../lib/useDismiss';
import { applyFeature } from '../lib/feature';
import type { CurrentUser, HouseholdLink, SharedProps } from '../types';

interface Feature {
    /** Route segment after the household, e.g. `lists` in /sunny-house/lists. */
    path: 'lists' | 'notes' | 'expenses';
    icon: LucideIcon;
    /** Background of the active tab, the feature's pastel (written out for Tailwind). */
    activeClass: string;
}

/** One tab per feature; new features (notes, recipes, ...) are added here. */
const features: Feature[] = [
    { path: 'lists', icon: ShoppingCart, activeClass: 'bg-feature-lists' },
    { path: 'notes', icon: NotebookPen, activeClass: 'bg-feature-notes' },
    { path: 'expenses', icon: Wallet, activeClass: 'bg-feature-expenses' },
];

export default function AppLayout({ children }: { children: ReactNode }) {
    const page = usePage<SharedProps>();
    const { user, households, household } = page.props;
    const currentUrl = page.url;
    const online = useOnline();
    const { t } = useTranslation();

    // Each feature has its own color (accent, and in Fancy the background). Reset when the
    // layout goes away (e.g. logout), so the login page doesn't keep the last feature's color.
    useEffect(() => {
        applyFeature(currentUrl);
        return () => applyFeature('/');
    }, [currentUrl]);

    return (
        <div className="mx-auto flex min-h-screen max-w-md flex-col text-fg">
            <header className="flex items-center justify-between gap-3 border-b border-border px-4 py-3">
                {household ? (
                    <HouseholdSwitcher current={household} households={households} />
                ) : (
                    <span className="font-fancy font-semibold">{t('app.name')}</span>
                )}
                {user && <UserMenu user={user} online={online} />}
            </header>

            {!online && (
                <p
                    role="status"
                    className="m-4 mb-0 flex items-center gap-2 rounded bg-warn-surface px-3 py-2 text-sm text-warn-fg"
                >
                    <WifiOff className="size-4 shrink-0" aria-hidden />
                    {t('app.offline')}
                </p>
            )}

            {/* Bottom padding keeps the last row visible above the tab bar. */}
            <main className="flex grow flex-col gap-6 p-4 pb-24">{children}</main>

            {household && (
                <nav
                    aria-label={t('app.sections')}
                    className="fixed inset-x-0 bottom-0 border-t border-border bg-surface-solid pb-[env(safe-area-inset-bottom)]"
                >
                    <ul className="mx-auto flex max-w-md justify-around">
                        {features.map((feature) => {
                            const href = `/${household.slug}/${feature.path}`;
                            const active = currentUrl === href || currentUrl.startsWith(`${href}/`);
                            const Icon = feature.icon;

                            return (
                                <li key={feature.path}>
                                    <Link
                                        href={href}
                                        aria-label={t(`features.${feature.path}`)}
                                        title={t(`features.${feature.path}`)}
                                        aria-current={active ? 'page' : undefined}
                                        className="flex p-2"
                                    >
                                        <span
                                            className={`flex rounded-full px-5 py-2 ${
                                                active
                                                    ? `${feature.activeClass} text-zinc-900`
                                                    : 'text-muted hover:text-fg'
                                            }`}
                                        >
                                            <Icon className="size-6" aria-hidden strokeWidth={active ? 2.5 : 2} />
                                        </span>
                                    </Link>
                                </li>
                            );
                        })}
                    </ul>
                </nav>
            )}
        </div>
    );
}

/** The current household; a dropdown to its settings and to the other households. */
function HouseholdSwitcher({ current, households }: { current: HouseholdLink; households: HouseholdLink[] }) {
    const others = households.filter((household) => household.slug !== current.slug);
    const menu = useDismiss();
    const { t } = useTranslation();
    // The layout stays mounted, so close the dropdown ourselves.
    const close = (event: MouseEvent<Element>) => event.currentTarget.closest('details')?.removeAttribute('open');

    return (
        <details ref={menu} className="relative">
            <summary className="font-fancy flex cursor-pointer list-none items-center gap-1 font-semibold">
                {current.name}
                <ChevronDown className="size-4" aria-hidden />
            </summary>
            <ul className="absolute start-0 z-10 mt-2 min-w-48 rounded border border-border bg-surface-solid py-1 shadow-lg">
                {others.map((household) => (
                    <li key={household.slug}>
                        <Link
                            href={`/${household.slug}/lists`}
                            onClick={close}
                            className="block px-4 py-2 hover:bg-surface-muted"
                        >
                            {household.name}
                        </Link>
                    </li>
                ))}
                <li className={others.length > 0 ? 'border-t border-border' : ''}>
                    <Link
                        href={`/${current.slug}/settings`}
                        onClick={close}
                        className="flex items-center gap-2 px-4 py-2 hover:bg-surface-muted"
                    >
                        <Settings className="size-4" aria-hidden />
                        {t('household.settings')}
                    </Link>
                </li>
            </ul>
        </details>
    );
}

/** Initials as a button; opens name, email and logout. */
function UserMenu({ user, online }: { user: CurrentUser; online: boolean }) {
    const { name, email } = user;
    const initials = name
        .split(/\s+/)
        .filter(Boolean)
        .slice(0, 2)
        .map((part) => part[0]?.toUpperCase())
        .join('');
    const menu = useDismiss();
    const [theme, setTheme] = useTheme();
    const [language, setLanguage] = useLanguage();
    const { t } = useTranslation();

    // The saved choices win over this browser's, e.g. on a new device or after logging in.
    // Only a saved value that changed is applied (so a local switch isn't undone while
    // its save is still on the way), and without saving it again.
    const applied = useRef<{ theme?: string; locale?: string }>({});
    useEffect(() => {
        if (user.theme && user.theme !== applied.current.theme) {
            applied.current.theme = user.theme;
            if (user.theme !== theme) {
                setTheme(user.theme, false);
            }
        }
        if (user.locale && user.locale !== applied.current.locale) {
            applied.current.locale = user.locale;
            if (user.locale !== language) {
                setLanguage(user.locale, false);
            }
        }
    }, [user.theme, user.locale, theme, language, setTheme, setLanguage]);

    return (
        <details ref={menu} className="relative">
            <summary
                className="flex size-9 cursor-pointer list-none items-center justify-center rounded-full bg-accent text-sm font-medium text-accent-fg"
                aria-label={t('user.menu', { name })}
                title={name}
            >
                {initials}
            </summary>
            <div className="absolute end-0 z-10 mt-2 min-w-56 rounded border border-border bg-surface-solid py-1 shadow-lg">
                <div className="border-b border-border px-4 py-2">
                    <p className="font-medium">{name}</p>
                    <p className="text-sm text-muted">{email}</p>
                </div>
                <div className="border-b border-border py-1" role="group" aria-label={t('user.design')}>
                    <p className="px-4 py-1 text-xs text-muted">{t('user.design')}</p>
                    {themes.map((option) => (
                        <button
                            key={option}
                            type="button"
                            onClick={() => setTheme(option)}
                            aria-pressed={theme === option}
                            className="flex w-full items-center justify-between px-4 py-2 text-start hover:bg-surface-muted"
                        >
                            {t(`themes.${option}`)}
                            {theme === option && <Check className="size-4" aria-hidden />}
                        </button>
                    ))}
                </div>
                <div className="border-b border-border py-1" role="group" aria-label={t('user.language')}>
                    <p className="px-4 py-1 text-xs text-muted">{t('user.language')}</p>
                    {languages.map((option) => (
                        <button
                            key={option.code}
                            type="button"
                            onClick={() => setLanguage(option.code)}
                            aria-pressed={language === option.code}
                            // Each language's name in its own language, so you find yours in any UI language.
                            lang={option.code}
                            className="flex w-full items-center justify-between px-4 py-2 text-start hover:bg-surface-muted"
                        >
                            {option.label}
                            {language === option.code && <Check className="size-4" aria-hidden />}
                        </button>
                    ))}
                </div>
                <Link
                    href="/profile"
                    // The layout stays mounted, so close the dropdown ourselves.
                    onClick={(event) => event.currentTarget.closest('details')?.removeAttribute('open')}
                    className="flex w-full items-center gap-2 border-b border-border px-4 py-2 text-start hover:bg-surface-muted"
                >
                    <UserRound className="size-4" aria-hidden />
                    {t('user.profile')}
                </Link>
                <Link
                    href="/logout"
                    method="post"
                    as="button"
                    disabled={!online}
                    onSuccess={() => void clearPageCaches()}
                    className="flex w-full items-center gap-2 px-4 py-2 text-start hover:bg-surface-muted disabled:opacity-40"
                >
                    <LogOut className="size-4" aria-hidden />
                    {t('user.logout')}
                </Link>
            </div>
        </details>
    );
}
