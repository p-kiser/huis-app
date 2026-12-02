import { Form } from '@inertiajs/react';

export default function Login() {
    return (
        <main className="mx-auto flex min-h-screen max-w-sm flex-col justify-center gap-6 p-4 text-zinc-900">
            <h1 className="text-2xl font-semibold">Anmelden</h1>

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
                            <span className="text-sm font-medium">E-Mail</span>
                            <input
                                type="email"
                                name="email"
                                required
                                autoComplete="username"
                                className="rounded border border-zinc-300 px-3 py-2"
                            />
                            {errors.email && <span className="text-sm text-red-600">{errors.email}</span>}
                        </label>

                        <label className="flex flex-col gap-1">
                            <span className="text-sm font-medium">Passwort</span>
                            <input
                                type="password"
                                name="password"
                                required
                                autoComplete="current-password"
                                className="rounded border border-zinc-300 px-3 py-2"
                            />
                            {errors.password && <span className="text-sm text-red-600">{errors.password}</span>}
                        </label>

                        <label className="flex items-center gap-2">
                            <input type="checkbox" name="remember" defaultChecked />
                            <span className="text-sm">Angemeldet bleiben</span>
                        </label>

                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded bg-zinc-900 px-4 py-2 font-medium text-white disabled:opacity-50"
                        >
                            Anmelden
                        </button>
                    </>
                )}
            </Form>
        </main>
    );
}
