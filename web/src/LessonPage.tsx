import { useRef, useState } from 'react'
import type { Lesson } from './api'
import { Bench } from './Bench'
import { Blocks } from './Blocks'
import { Code } from './Code'
import { Inline } from './Inline'

type Link = { id: string; title: string }
type Props = {
  lesson: Lesson
  /** 0 is the lesson itself, 1 the first exercise, and so on. */
  step: number
  passed: string[]
  previous?: Link
  next: Link
  onPassed: (key: string) => void
}

/** How a passed exercise is remembered, such as `03-types/1`. */
export const exerciseKey = (lesson: Lesson, step: number) => `${lesson.id}/${step}`

export function LessonPage({ lesson, step, passed, previous, next, onPassed }: Props) {
  const bench = useRef<HTMLDivElement>(null)
  const samples = lesson.blocks.filter((b) => b.kind === 'code').map((b) => b.code)
  const [opened, setOpened] = useState<{ code: string; time: number; from: HTMLElement }>()

  const exercise = lesson.exercises[step - 1]
  const last = step === lesson.exercises.length
  const onward = last
    ? { href: `#/${next.id}`, label: `Next: ${next.title}` }
    : { href: `#/${lesson.id}/${step + 1}`, label: exercise ? `Exercise ${step + 1}` : lesson.project ? 'Start building' : 'Start the exercises' }
  const back = exercise
    ? { href: step === 1 ? `#/${lesson.id}` : `#/${lesson.id}/${step - 1}`, label: step === 1 ? 'Back to the lesson' : `Exercise ${step - 1}` }
    : previous && { href: `#/${previous.id}`, label: previous.title }

  function open(code: string, from: HTMLElement) {
    setOpened({ code, time: Date.now(), from })
    // On a narrow screen the editor is below the text.
    requestAnimationFrame(() => bench.current?.scrollIntoView({ block: 'nearest' }))
  }

  const sample: string | undefined = opened?.code ?? samples[0]
  // A project's brief may have no sample. Then the editor already holds the project.
  const task = exercise ?? (sample === undefined ? lesson.exercises[0] : undefined)
  const taskStep = step || 1

  return (
    <div className="lesson">
      <article>
        <nav className="tabs" aria-label="Steps in this lesson">
          <a href={`#/${lesson.id}`} aria-current={step === 0 ? 'step' : undefined}>{lesson.project ? 'Brief' : 'Learn'}</a>
          {lesson.exercises.map((e, i) => (
            <a key={e.title} href={`#/${lesson.id}/${i + 1}`} aria-current={step === i + 1 ? 'step' : undefined} title={e.title}>
              {lesson.project ? 'Build' : `Exercise ${i + 1}`}
              {passed.includes(exerciseKey(lesson, i + 1)) && <span className="tick" aria-label="done"> ✓</span>}
            </a>
          ))}
        </nav>

        {exercise ? (
          <>
            <p className="count">{lesson.title}</p>
            <h1>{exercise.title}</h1>
            <Blocks blocks={exercise.blocks} onOpen={open} />
            {exercise.hints.map((hint, i) => (
              <details className="help" key={hint}>
                <summary>{exercise.hints.length > 1 ? `Hint ${i + 1}` : 'Hint'}</summary>
                <p><Inline text={hint} /></p>
              </details>
            ))}
            <details className="help">
              <summary>Show a solution</summary>
              <p>Try the hints first. You learn most from the part where it doesn't work yet.</p>
              <Code code={exercise.solution} />
            </details>
          </>
        ) : (
          <>
            <p className="count">{lesson.project ? 'Project' : 'Lesson'}</p>
            <h1>{lesson.title}</h1>
            <div className="goals">
              <p>After this you can:</p>
              <ul>{lesson.goals.map((g) => <li key={g}><Inline text={g} /></li>)}</ul>
            </div>
            <Blocks blocks={lesson.blocks} onOpen={open} />
            {lesson.react && (
              <aside>
                <h2>If you know React</h2>
                <p><Inline text={lesson.react} /></p>
              </aside>
            )}
          </>
        )}

        <nav className="steps" aria-label="Previous and next">
          {back && <a href={back.href}>← {back.label}</a>}
          <a className="next" href={onward.href}>{onward.label} →</a>
        </nav>
      </article>

      <div className="bench-side" ref={bench}>
        {task ? (
          <Bench key={taskStep} id={exerciseKey(lesson, taskStep)} original={task.start} exercise={task} next={exercise && onward} onPassed={() => onPassed(exerciseKey(lesson, taskStep))} />
        ) : (
          <Bench key={opened?.time ?? 0} id={`${lesson.id}/sample-${samples.indexOf(sample)}`} original={sample} autoRun={!!opened} onBack={opened && (() => opened.from.scrollIntoView({ block: 'center' }))} />
        )}
      </div>
    </div>
  )
}
