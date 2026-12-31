import { useEffect, useEffectEvent, useState } from 'react'
import { HOSTED, runCode, type Exercise, type Output } from './api'
import { readChecks, readPrinted, withChecks, type Check } from './checks'
import { Editor } from './Editor'
import { Inline } from './Inline'
import { useStored } from './storage'

type Props = {
  /** Where to keep the learner's changes. */
  id: string
  original: string
  exercise?: Exercise
  /** Run as soon as it opens. */
  autoRun?: boolean
  next?: { href: string; label: string }
  onPassed?: () => void
  /** Returns to where the sample was opened. Only shown when the editor is below the text. */
  onBack?: () => void
}

/** The editor, its buttons, and what came out. */
export function Bench({ id, original, exercise, autoRun, next, onPassed, onBack }: Props) {
  const [draft, setDraft] = useStored<string | null>(`rustic:draft:${id}`, null)
  const [version, setVersion] = useState(0)
  const [busy, setBusy] = useState<'run' | 'check'>()
  const [output, setOutput] = useState<Output>()
  const [checks, setChecks] = useState<Check[]>()
  const [problem, setProblem] = useState('')
  const code = draft ?? original

  async function go(action: 'run' | 'test' | 'check') {
    if (busy) return
    setBusy(action === 'check' ? 'check' : 'run')
    setProblem('')
    try {
      const tested = action === 'check' && exercise?.tests
      const result = await runCode(tested ? withChecks(code, exercise) : code, tested || action === 'test' ? 'test' : 'run')
      const checked = action !== 'check' || !exercise ? undefined : tested ? readChecks(result.stdout, exercise.checks) : [readPrinted(result, exercise.prints ?? '')]
      setOutput(result)
      setChecks(checked)
      if (checked?.every((c) => c.passed)) onPassed?.()
    } catch (e) {
      setOutput(undefined)
      setChecks(undefined)
      setProblem((e as Error).message)
    } finally {
      setBusy(undefined)
    }
  }

  const start = useEffectEvent(() => autoRun && go('run'))
  useEffect(() => {
    start()
  }, [])

  function reset() {
    setDraft(null)
    setOutput(undefined)
    setChecks(undefined)
    setVersion(version + 1)
  }

  const passed = checks?.filter((c) => c.passed).length ?? 0
  const allPassed = checks !== undefined && passed === checks.length
  const compiled = output?.compiled
  const good = checks ? allPassed : output?.success
  const time = output && (output.totalMs === undefined ? `compiled in ${output.compileMs} ms, ran in ${output.runMs} ms` : `took ${(output.totalMs / 1000).toFixed(1)} s`)
  const status = busy
    ? busy === 'check' ? 'Checking…' : 'Compiling…'
    : !output
      ? 'Output'
      : !compiled
        ? "Didn't compile. Read the first error. It says what is wrong and on which line."
        : checks
          ? allPassed ? 'Well done, everything passed.' : `${passed} of ${checks.length} passed. Look at the first one that didn't.`
          : `${output.success ? 'Finished' : 'Stopped with an error'} · ${time}`

  return (
    <section className="bench" aria-label="Code">
      <div className="bar">
        {exercise && <button className="primary" disabled={!!busy} onClick={() => go('check')} title="⌘ Enter or Ctrl Enter">Check</button>}
        <button className={exercise ? '' : 'primary'} disabled={!!busy} onClick={() => go('run')} title={exercise ? undefined : '⌘ Enter or Ctrl Enter'}>Run</button>
        {!exercise && code.includes('#[test]') && <button disabled={!!busy} onClick={() => go('test')}>Run tests</button>}
        {code !== original && <button onClick={reset}>Start again</button>}
        {onBack && <button className="back" onClick={onBack}>↑ Keep reading</button>}
      </div>
      <Editor key={version} initial={code} onChange={setDraft} onRun={() => go(exercise ? 'check' : 'run')} />
      <div className="output" aria-live="polite" data-state={output && !busy ? (good ? 'good' : 'bad') : undefined}>
        <p className="status">{status}</p>
        {problem && <pre className="error">{problem}</pre>}
        {output && !busy && (
          <>
            {checks && compiled && (
              <ul className="checks">
                {checks.map((c, i) => (
                  <li key={i} data-passed={c.passed}>
                    <span aria-label={c.passed ? 'passed' : 'not passed'}>{c.passed ? '✓' : '✗'}</span>
                    <div>
                      <Inline text={c.name} />
                      {c.message && <pre>{c.message}</pre>}
                    </div>
                  </li>
                ))}
              </ul>
            )}
            {allPassed && next && <a className="onward" href={next.href}>{next.label} →</a>}
            {output.stdout && !checks && <pre>{output.stdout}</pre>}
            {output.stderr && !allPassed && <pre className="error">{output.stderr}</pre>}
            {checks && !compiled && output.stderr.includes('rustic_checks') && (
              <p className="hint">If the error mentions <code>rustic_checks</code>, the checks couldn't use your code. Keep the names and types the exercise asks for.</p>
            )}
          </>
        )}
        {!output && !busy && !problem && (
          <p className="hint">
            {exercise ? 'Run shows what your program prints. Check tests your answer.' : 'Press Run to compile this with the real Rust compiler.'}
            {HOSTED && <> Your code is sent to the <a href="https://play.rust-lang.org">Rust Playground</a> to run, so leave out anything private.</>}
          </p>
        )}
      </div>
    </section>
  )
}
