import { useTranslation } from 'react-i18next';

import { useServerMessage } from '../i18n/serverMessages';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    const { t, i18n } = useTranslation();
    const serverMessage = useServerMessage();

    // Our own messages are keys (e.g. errors.noHousehold); otherwise a generic text per
    // status, and as a last resort the server's own (English) message.
    const statusKey = `errors.status.${error.status}`;
    const text = i18n.exists(error.message)
        ? serverMessage(error.message)
        : i18n.exists(statusKey)
          ? t(statusKey as never)
          : error.message;

    return (
        <div className="flex min-h-screen items-center justify-center px-6 text-fg">
            <main className="flex items-center gap-4 text-muted">
                <span className="font-fancy border-e border-border pe-4 text-lg font-medium text-fg">
                    {error.status}
                </span>
                <p className="text-sm">{text}</p>
            </main>
        </div>
    );
}
