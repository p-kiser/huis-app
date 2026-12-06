import { useServerMessage } from '../i18n/serverMessages';

/** A validation message from the server under a field; nothing when there is none. */
export function FieldError({ message }: { message: string | undefined }) {
    const serverMessage = useServerMessage();

    if (!message) {
        return null;
    }

    return <span className="block text-sm text-danger">{serverMessage(message)}</span>;
}
