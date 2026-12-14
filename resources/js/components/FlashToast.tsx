import { usePage } from '@inertiajs/react';

export default function FlashToast() {
    const { toast } = usePage().flash as { toast?: string };

    if (typeof toast !== 'string') {
        return null;
    }

    return (
        <div className="fixed bottom-6 left-1/2 z-50 -translate-x-1/2 rounded-lg bg-zinc-900 px-5 py-3 text-sm text-white shadow-lg dark:bg-white dark:text-zinc-900">
            {toast}
        </div>
    );
}
