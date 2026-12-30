import { useEffect, useState } from 'react'
import { HOSTED, searchCode, type SearchResult } from './api'

export function SeekPage() {
  const [query, setQuery] = useState('impl')
  const [result, setResult] = useState<SearchResult>()
  const [problem, setProblem] = useState('')

  useEffect(() => {
    if (!query.trim()) return setResult(undefined)
    const request = new AbortController()
    const wait = setTimeout(() => {
      searchCode(query, request.signal).then(
        (r) => {
          setResult(r)
          setProblem('')
        },
        (e: Error) => request.signal.aborted || setProblem(e.message),
      )
    }, 120)
    return () => {
      clearTimeout(wait)
      request.abort()
    }
  }, [query])

  const files = Object.entries(Object.groupBy(result?.hits ?? [], (h) => h.file))

  return (
    <div className="project">
      <h1>Seek</h1>
      <p>
        A text search that uses every core of your computer. This box searches all the Rust code in this project
        {HOSTED && ', using a small copy of the same rules in your browser'}. Lowercase ignores case, and a capital letter makes it exact.
      </p>
      <input className="search" type="search" aria-label="Search the Rust code" placeholder="Try match, unsafe or Mutex" value={query} onChange={(e) => setQuery(e.target.value)} />
      {problem && <p className="error" role="alert">{problem}</p>}
      {result && (
        <p className="stats" aria-live="polite">
          {result.total === 0 ? 'Nothing found' : `${result.total} lines`}
          {result.total > result.hits.length && `, showing the first ${result.hits.length}`} · {result.searched} files in{' '}
          {(result.micros / 1000).toFixed(1)} ms
        </p>
      )}
      {files.map(([file, hits]) => {
        const lesson = file.match(/^lessons\/(.+)\.rs$/)?.[1]
        return (
          <section className="hits" key={file}>
            <h2>{lesson ? <a href={`#/${lesson}`}>{file}</a> : file}</h2>
            <ol>
              {hits!.map((h) => (
                <li key={h.line}>
                  <span>{h.line}</span>
                  <code>{h.parts.map(([text, match], i) => (match ? <mark key={i}>{text}</mark> : text))}</code>
                </li>
              ))}
            </ol>
          </section>
        )
      })}
      <h2>Use it in your terminal</h2>
      <pre>cargo install --path projects/seek{'\n'}seek "fn main" ~/Developer --ext rs</pre>
      <p>
        The code is in <code>projects/seek</code>. It builds on <a href="#/23-threads">threads</a>,{' '}
        <a href="#/24-shared-state">atomics</a> and <a href="#/12-errors">errors</a>, with no outside packages.
      </p>
    </div>
  )
}
