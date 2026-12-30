import { useState } from 'react'
import { HOSTED, runCode, type Lesson, type Output } from './api'
import { Editor } from './Editor'
import { Inline } from './Inline'
import { useStored } from './storage'

type Link = { id: string; title: string }
type Props = { lesson: Lesson; number: number; previous?: Link; next: Link; onDone: () => void }

export function LessonPage({ lesson, number, previous, next, onDone }: Props) {
  const [draft, setDraft] = useStored<string | null>(`rustic:code:${lesson.id}`, null)
  const [version, setVersion] = useState(0)
  const [running, setRunning] = useState(false)
  const [output, setOutput] = useState<Output>()
  const [problem, setProblem] = useState('')
  const code = draft ?? lesson.code

  async function run(mode: 'run' | 'test') {
    if (running) return
    setRunning(true)
    setProblem('')
    try {
      const result = await runCode(code, mode)
      setOutput(result)
      if (result.success) onDone()
    } catch (e) {
      setOutput(undefined)
      setProblem((e as Error).message)
    } finally {
      setRunning(false)
    }
  }

  function reset() {
    setDraft(null)
    setOutput(undefined)
    setVersion(version + 1)
  }

  const status = running
    ? 'Compiling…'
    : !output
      ? 'Output'
      : !output.compiled
        ? "Didn't compile. Read the first error; it usually says how to fix it."
        : `${output.success ? 'Finished' : 'Stopped with an error'} · ${output.totalMs === undefined ? `compiled in ${output.compileMs} ms, ran in ${output.runMs} ms` : `took ${(output.totalMs / 1000).toFixed(1)} s`}`

  return (
    <div className="lesson">
      <article>
        <p className="count">Lesson {number}</p>
        <h1>{lesson.title}</h1>
        {lesson.text.map((p) => <p key={p}><Inline text={p} /></p>)}
        <aside>
          <h2>If you know React</h2>
          <p><Inline text={lesson.react} /></p>
        </aside>
        <h2>Try this</h2>
        <ul>{lesson.tries.map((t) => <li key={t}><Inline text={t} /></li>)}</ul>
        <nav className="steps" aria-label="Previous and next">
          {previous && <a href={`#/${previous.id}`}>← {previous.title}</a>}
          <a className="next" href={`#/${next.id}`}>{next.title} →</a>
        </nav>
      </article>
      <section className="bench" aria-label="Code">
        <div className="bar">
          <button className="primary" disabled={running} onClick={() => run('run')} title="⌘ Enter or Ctrl Enter">Run</button>
          {code.includes('#[test]') && <button disabled={running} onClick={() => run('test')}>Run tests</button>}
          {code !== lesson.code && <button onClick={reset}>Undo my changes</button>}
        </div>
        <Editor key={version} initial={code} onChange={setDraft} onRun={() => run('run')} />
        <div className="output" aria-live="polite" data-state={output && !running ? (output.success ? 'good' : 'bad') : undefined}>
          <p className="status">{status}</p>
          {problem && <pre className="error">{problem}</pre>}
          {output && !running && (
            <>
              {output.stdout && <pre>{output.stdout}</pre>}
              {output.stderr && <pre className="error">{output.stderr}</pre>}
            </>
          )}
          {!output && !running && !problem && (
            <p className="hint">
              Press Run to compile this with the real Rust compiler.
              {HOSTED && <> Your code is sent to the <a href="https://play.rust-lang.org">Rust Playground</a> to run, so leave out anything private.</>}
            </p>
          )}
        </div>
      </section>
    </div>
  )
}
