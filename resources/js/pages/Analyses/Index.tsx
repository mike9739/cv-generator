import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import FlashToast from '../../components/FlashToast';
import type { Analysis } from '../../types';

interface Props {
    analyses: Analysis[];
}

const inputClass =
    'w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900 shadow-sm outline-none focus:border-indigo-500 focus:ring-2 focus:ring-indigo-200 dark:border-zinc-700 dark:bg-zinc-900 dark:text-zinc-100';

export default function Index({ analyses }: Props) {
    const { data, setData, post, processing, errors } = useForm<{
        cv_file: File | null;
        cv_text: string;
        vacancy: string;
    }>({
        cv_file: null,
        cv_text: '',
        vacancy: '',
    });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        post('/analyses', { forceFormData: true });
    }

    return (
        <>
            <Head title="CV Optimizer" />
            <FlashToast />

            <div className="min-h-screen bg-zinc-50 text-zinc-900 dark:bg-zinc-950 dark:text-zinc-100">
                <header className="border-b border-zinc-200 bg-white dark:border-zinc-800 dark:bg-zinc-900">
                    <div className="mx-auto flex max-w-5xl items-center justify-between px-6 py-5">
                        <div>
                            <h1 className="text-lg font-semibold">CV Optimizer</h1>
                            <p className="text-sm text-zinc-500 dark:text-zinc-400">
                                Tailor your CV to IT vacancies, powered by DeepSeek.
                            </p>
                        </div>
                        <span className="rounded-full bg-indigo-50 px-3 py-1 text-xs font-medium text-indigo-700 dark:bg-indigo-500/10 dark:text-indigo-300">
                            IT roles only
                        </span>
                    </div>
                </header>

                <main className="mx-auto max-w-5xl px-6 py-10">
                    <form onSubmit={submit} className="grid gap-6 lg:grid-cols-2">
                        <div>
                            <label className="mb-2 block text-sm font-medium">Your current CV</label>

                            <label className="flex cursor-pointer flex-col items-center justify-center gap-2 rounded-lg border-2 border-dashed border-zinc-300 bg-white px-4 py-6 text-center transition-colors hover:border-indigo-400 dark:border-zinc-700 dark:bg-zinc-900">
                                <span className="text-sm font-medium text-zinc-700 dark:text-zinc-300">
                                    {data.cv_file ? data.cv_file.name : 'Upload a PDF, Markdown, or text file'}
                                </span>
                                <span className="text-xs text-zinc-500">.pdf · .md · .markdown · .txt</span>
                                <input
                                    type="file"
                                    accept=".pdf,.md,.markdown,.txt"
                                    className="hidden"
                                    onChange={(event) => setData('cv_file', event.target.files?.[0] ?? null)}
                                />
                            </label>

                            <div className="my-3 flex items-center gap-3 text-xs text-zinc-400">
                                <span className="h-px flex-1 bg-zinc-200 dark:bg-zinc-800" />
                                or paste it below
                                <span className="h-px flex-1 bg-zinc-200 dark:bg-zinc-800" />
                            </div>

                            <textarea
                                value={data.cv_text}
                                onChange={(event) => setData('cv_text', event.target.value)}
                                rows={12}
                                placeholder="Paste your current CV here…"
                                className={inputClass}
                            />
                            {errors.cv_file && <p className="mt-2 text-sm text-red-600">{errors.cv_file}</p>}
                            {errors.cv_text && <p className="mt-2 text-sm text-red-600">{errors.cv_text}</p>}
                        </div>

                        <div>
                            <label className="mb-2 block text-sm font-medium">Job vacancy</label>
                            <textarea
                                value={data.vacancy}
                                onChange={(event) => setData('vacancy', event.target.value)}
                                rows={18}
                                placeholder="Paste the job description here…"
                                className={inputClass}
                            />
                            {errors.vacancy && <p className="mt-2 text-sm text-red-600">{errors.vacancy}</p>}
                        </div>

                        <div className="lg:col-span-2">
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-lg bg-indigo-600 px-5 py-2.5 text-sm font-semibold text-white shadow-sm hover:bg-indigo-500 disabled:cursor-not-allowed disabled:opacity-60"
                            >
                                {processing ? 'Analyzing…' : 'Analyze match'}
                            </button>
                        </div>
                    </form>

                    {analyses.length > 0 && (
                        <section className="mt-14">
                            <h2 className="text-xs font-semibold uppercase tracking-wider text-zinc-500">
                                Recent analyses
                            </h2>
                            <ul className="mt-4 divide-y divide-zinc-200 dark:divide-zinc-800">
                                {analyses.map((analysis) => (
                                    <li key={analysis.id}>
                                        <Link
                                            href={`/analyses/${analysis.id}`}
                                            className="flex items-center justify-between py-3"
                                        >
                                            <span className="font-medium">
                                                {analysis.report.job_title || 'Untitled'}
                                            </span>
                                            <ScoreBadge score={analysis.report.match_score} />
                                        </Link>
                                    </li>
                                ))}
                            </ul>
                        </section>
                    )}
                </main>
            </div>
        </>
    );
}

function ScoreBadge({ score }: { score: number }) {
    const tone =
        score >= 75
            ? 'bg-emerald-100 text-emerald-700 dark:bg-emerald-500/10 dark:text-emerald-300'
            : score >= 50
              ? 'bg-amber-100 text-amber-700 dark:bg-amber-500/10 dark:text-amber-300'
              : 'bg-red-100 text-red-700 dark:bg-red-500/10 dark:text-red-300';

    return <span className={`rounded-full px-2.5 py-0.5 text-xs font-semibold ${tone}`}>{score}/100</span>;
}
