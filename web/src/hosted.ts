import type { Lesson, Output, SearchResult } from './api'

/**
 * The same three calls as the local server, for a site with no server of its own.
 * Code runs in the sandbox of the official Rust Playground.
 */
const PLAYGROUND = 'https://play.rust-lang.org/execute'

async function get<T>(path: string): Promise<T> {
  // Always ask if there's a newer file, so lessons match this version of the app.
  const response = await fetch(path, { cache: 'no-cache' }).catch(() => undefined)
  if (!response?.ok) throw new Error('Check your internet connection and try again.')
  return response.json()
}

export const getLessons = () => get<Lesson[]>('/lessons.json')

export async function runCode(code: string, mode: 'run' | 'test'): Promise<Output> {
  const started = performance.now()
  const response = await fetch(PLAYGROUND, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ channel: 'stable', mode: 'debug', edition: '2024', crateType: 'bin', tests: mode === 'test', backtrace: false, code }),
    signal: AbortSignal.timeout(30_000),
  }).catch(() => undefined)
  if (!response) throw new Error("The Rust Playground didn't answer. It's sometimes slow, so try again. If that doesn't help, check your internet connection.")
  if (response.status === 429) throw new Error('The Rust Playground is busy. Wait a moment and try again.')
  if (!response.ok && /timed out/.test(await response.clone().text())) {
    return { success: false, compiled: true, stdout: '', stderr: 'Your program was stopped after 10 seconds. Is there a loop that never ends?', totalMs: Math.round(performance.now() - started) }
  }
  if (!response.ok) throw new Error(`The Rust Playground answered ${response.status}. Try again in a moment.`)
  const result = (await response.json()) as { success: boolean; stdout: string; stderr: string }
  return {
    success: result.success,
    // Cargo prints this line only once the program has been built.
    compiled: /^\s+Running /m.test(result.stderr),
    stdout: result.stdout,
    stderr: withoutCargoProgress(result.stderr),
    totalMs: Math.round(performance.now() - started),
  }
}

/** Leaves the compiler's and program's own messages. */
export const withoutCargoProgress = (stderr: string) =>
  stderr
    .split('\n')
    .filter((line) => !/^\s+(Compiling|Finished|Running) |^error: test failed, to rerun/.test(line))
    .join('\n')
    .trim()

let sources: Promise<[file: string, text: string][]> | undefined

export async function searchCode(q: string, signal: AbortSignal): Promise<SearchResult> {
  sources ??= get<[string, string][]>('/sources.json').catch((e) => {
    sources = undefined // so the next search tries again
    throw e
  })
  const files = await sources
  signal.throwIfAborted()
  const started = performance.now()
  const hits = files.flatMap(([file, text]) => searchText(file, text, q.trim()))
  return { hits: hits.slice(0, 200), total: hits.length, searched: files.length, micros: (performance.now() - started) * 1000 }
}

/** ASCII only, like Seek, so positions stay the same. */
const lower = (s: string) => s.replace(/[A-Z]/g, (c) => c.toLowerCase())

/** The matching rules of projects/seek: lowercase ignores case, a capital makes it exact. */
export function searchText(file: string, text: string, query: string): SearchResult['hits'] {
  const exact = /[A-Z]/.test(query)
  return text.split(/\r?\n/).flatMap((line, i) => {
    const within = exact ? line : lower(line)
    const parts: [string, boolean][] = []
    let at = 0
    for (let next = within.indexOf(query); next !== -1; next = within.indexOf(query, at)) {
      if (next > at) parts.push([line.slice(at, next), false])
      at = next + query.length
      parts.push([line.slice(next, at), true])
    }
    if (!parts.length) return []
    if (at < line.length) parts.push([line.slice(at), false])
    return [{ file, line: i + 1, parts }]
  })
}
