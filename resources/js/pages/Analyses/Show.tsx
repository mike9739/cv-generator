import { Head, Link, router } from '@inertiajs/react';
import ReactMarkdown from 'react-markdown';
import { useState } from 'react';

import FlashToast from '../../components/FlashToast';
import type { Analysis } from '../../types';

interface Props {
    analysis: Analysis;
}

const secondaryButton =
    'rounded-lg border border-zinc-300 px-3 py-1.5 text-sm font-medium text-zinc-700 hover:bg-zinc-50 dark:border-zinc-700 dark:text-zinc-300 dark:hover:bg-zinc-800';

const primaryButton =
    'rounded-lg bg-indigo-600 px-5 py-2.5 text-sm font-semibold text-white shadow-sm hover:bg-indigo-500 disabled:cursor-not-allowed disabled:opacity-60';

const card = 'rounded-xl border border-zinc-200 bg-white p-6 shadow-sm dark:border-zinc-800 dark:bg-zinc-900';

const sectionTitle = 'text-sm font-semibold uppercase tracking-wider text-zinc-500';

export default function Show({ analysis }: Props) {
    const { report } = analysis;
    const [generating, setGenerating] = useState(false);
    const [copied, setCopied] = useState(false);

    function generate() {
        setGenerating(true);
        router.post(
            `/analyses/${analysis.id}/cv`,
            {},
            {
                preserveScroll: true,
                onFinish: () => setGenerating(false),
            },
        );
    }

    async function copy() {
        if (!analysis.optimized_cv) return;
        await navigator.clipboard.writeText(analysis.optimized_cv);
        setCopied(true);
        window.setTimeout(() => setCopied(false), 1500);
    }

    function downloadPdf() {
        window.print();
    }

    return (
        <>
            <Head title={report.job_title || 'Analysis'} />
            <FlashToast />

            <div className="min-h-screen bg-zinc-50 text-zinc-900 dark:bg-zinc-950 dark:text-zinc-100">
                <header className="border-b border-zinc-200 bg-white print:hidden dark:border-zinc-800 dark:bg-zinc-900">
                    <div className="mx-auto flex max-w-5xl items-center justify-between px-6 py-5">
                        <div>
                            <h1 className="text-lg font-semibold">{report.job_title || 'Untitled vacancy'}</h1>
                            <Link href="/" className="text-sm text-indigo-600 hover:underline dark:text-indigo-400">
                                ← New analysis
                            </Link>
                        </div>
                        <ScoreBadge score={report.match_score} />
                    </div>
                </header>

                <main className="mx-auto max-w-5xl space-y-8 px-6 py-10 print:max-w-none print:p-0">
                    {!report.is_it_role && (
                        <div className="rounded-lg border border-amber-300 bg-amber-50 px-4 py-3 text-sm text-amber-800 print:hidden dark:border-amber-500/40 dark:bg-amber-500/10 dark:text-amber-300">
                            This vacancy doesn&apos;t look like an IT role, so this tool can&apos;t optimize a CV for
                            it.
                        </div>
                    )}

                    <section className={`${card} print:hidden`}>
                        <h2 className={sectionTitle}>Match summary</h2>
                        <p className="mt-3 leading-relaxed">{report.summary}</p>
                    </section>

                    <div className="grid gap-6 print:hidden lg:grid-cols-2">
                        <SkillList title="Matched skills" tone="good" items={report.matched_skills} />
                        <SkillList title="Missing skills" tone="bad" items={report.missing_skills} />
                    </div>

                    <div className="grid gap-6 print:hidden lg:grid-cols-2">
                        <BulletList title="Strengths" items={report.strengths} />
                        <BulletList title="Suggested improvements" items={report.improvements} />
                    </div>

                    <section className={card}>
                        <div className="flex items-center justify-between print:hidden">
                            <h2 className={sectionTitle}>Optimized CV</h2>
                            {analysis.optimized_cv && (
                                <div className="flex gap-2">
                                    <button onClick={copy} className={secondaryButton}>
                                        {copied ? 'Copied!' : 'Copy'}
                                    </button>
                                    <button onClick={downloadPdf} className={secondaryButton}>
                                        Download PDF
                                    </button>
                                </div>
                            )}
                        </div>

                        {analysis.optimized_cv ? (
                            <div className="resume mt-4 rounded-lg bg-white p-8 print:mt-0 print:rounded-none print:p-0 dark:bg-zinc-950">
                                <ReactMarkdown>{analysis.optimized_cv}</ReactMarkdown>
                            </div>
                        ) : (
                            <div className="mt-4">
                                {report.is_it_role ? (
                                    <button onClick={generate} disabled={generating} className={primaryButton}>
                                        {generating ? 'Generating…' : 'Generate optimized CV'}
                                    </button>
                                ) : (
                                    <p className="text-sm text-zinc-500">Generation is unavailable for non-IT roles.</p>
                                )}
                            </div>
                        )}
                    </section>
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

function SkillList({ title, tone, items }: { title: string; tone: 'good' | 'bad'; items: string[] }) {
    const chip =
        tone === 'good'
            ? 'bg-emerald-100 text-emerald-700 dark:bg-emerald-500/10 dark:text-emerald-300'
            : 'bg-red-100 text-red-700 dark:bg-red-500/10 dark:text-red-300';

    return (
        <section className={card}>
            <h2 className={sectionTitle}>{title}</h2>
            {items.length > 0 ? (
                <div className="mt-3 flex flex-wrap gap-2">
                    {items.map((item, index) => (
                        <span key={index} className={`rounded-full px-3 py-1 text-xs font-medium ${chip}`}>
                            {item}
                        </span>
                    ))}
                </div>
            ) : (
                <p className="mt-3 text-sm text-zinc-500">None</p>
            )}
        </section>
    );
}

function BulletList({ title, items }: { title: string; items: string[] }) {
    return (
        <section className={card}>
            <h2 className={sectionTitle}>{title}</h2>
            {items.length > 0 ? (
                <ul className="mt-3 space-y-2">
                    {items.map((item, index) => (
                        <li key={index} className="flex gap-2 text-sm">
                            <span aria-hidden>•</span>
                            <span>{item}</span>
                        </li>
                    ))}
                </ul>
            ) : (
                <p className="mt-3 text-sm text-zinc-500">None</p>
            )}
        </section>
    );
}
