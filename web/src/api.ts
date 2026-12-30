import * as hosted from './hosted'

export type Lesson = {
  id: string
  title: string
  stage: string
  react: string
  tries: string[]
  text: string[]
  code: string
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
