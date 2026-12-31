import * as hosted from './hosted'

export type Lesson = {
  id: string
  title: string
  stage: string
  /** A bigger build that uses the lessons before it. */
  project: boolean
  goals: string[]
  react: string | null
  blocks: Block[]
  exercises: Exercise[]
}

export type Block =
  | { kind: 'text' | 'heading' | 'note' | 'diagram'; text: string }
  | { kind: 'list'; items: string[] }
  | { kind: 'question'; text: string; answer: string }
  | { kind: 'code'; code: string; output: string; fails: boolean }

export type Exercise = {
  title: string
  blocks: Block[]
  hints: string[]
  start: string
  solution: string
  /** What the program must print, for exercises without checks. */
  prints: string | null
  checks: string[]
  /** Rust tests, one for each check, that go under the learner's code. */
  tests: string
}

export type Output = {
  success: boolean
  compiled: boolean
  stdout: string
  stderr: string
  /** From the local server. */
  compileMs?: number
  runMs?: number
  /** From the hosted site, which can only time the whole trip. */
  totalMs?: number
}

export type SearchResult = {
  hits: { file: string; line: number; parts: [text: string, match: boolean][] }[]
  total: number
  searched: number
  micros: number
}

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  let response: Response
  try {
    response = await fetch(path, init)
  } catch (error) {
    if (init?.signal?.aborted) throw error
    throw new Error("The Rustic server isn't running. Start it with: cargo run -p rustic")
  }
  if (!response.ok) throw new Error((await response.text()) || `The server answered ${response.status}`)
  return response.json()
}

const local = {
  getLessons: () => request<Lesson[]>('/api/lessons'),

  runCode: (code: string, mode: 'run' | 'test') =>
    request<Output>('/api/run', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ code, mode }),
    }),

  searchCode: (q: string, signal: AbortSignal) => request<SearchResult>(`/api/search?q=${encodeURIComponent(q)}`, { signal }),
}

/** The hosted site has no Rustic server, because that must never face the internet. See hosted.ts. */
export const HOSTED = import.meta.env.MODE === 'hosted'
export const { getLessons, runCode, searchCode } = HOSTED ? hosted : local
