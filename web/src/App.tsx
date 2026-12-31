import { useEffect, useRef, useState, useSyncExternalStore } from 'react'
import { getLessons, type Lesson } from './api'
import { exerciseKey, LessonPage } from './LessonPage'
import { LifePage } from './LifePage'
import { SeekPage } from './SeekPage'
import { useStored } from './storage'

const PROJECTS = [
  { id: 'life', title: 'Life', note: 'WebAssembly' },
  { id: 'seek', title: 'Seek', note: 'Threads' },
]

const useHash = () =>
  useSyncExternalStore(
    (changed) => {
      addEventListener('hashchange', changed)
      return () => removeEventListener('hashchange', changed)
    },
    () => location.hash.slice(2),
  )

export function App() {
  const [lessons, setLessons] = useState<Lesson[]>([])
  const [problem, setProblem] = useState('')
  const [passed, setPassed] = useStored<string[]>('rustic:passed', [])
  const [menuOpen, setMenuOpen] = useState(false) // phones
  const [folded, setFolded] = useStored('rustic:folded', false) // wider screens
  const [closed, setClosed] = useStored<string[]>('rustic:closed', [])
  const main = useRef<HTMLElement>(null)
  const [page, step] = useHash().split('/')

  useEffect(() => {
    getLessons().then(setLessons, (e: Error) => setProblem(e.message))
  }, [])

  const project = PROJECTS.find((p) => p.id === page)
  const finished = (l: Lesson) => l.exercises.filter((_, i) => passed.includes(exerciseKey(l, i + 1))).length
  const isDone = (l: Lesson) => finished(l) === l.exercises.length
  // With no address, carry on from the first lesson that isn't finished.
  const lesson = lessons.find((l) => l.id === page) ?? lessons.find((l) => !isDone(l)) ?? lessons[0]
  const [opened, setOpened] = useState<string>()
  if (!page && lesson && !opened) setOpened(lesson.id) // so finishing a lesson doesn't jump ahead
  const shown = page ? lesson : (lessons.find((l) => l.id === opened) ?? lesson)
  const current = project?.id ?? shown?.id
  const title = project?.title ?? shown?.title

  useEffect(() => {
    if (title) document.title = `${title} · Rustic`
    main.current?.scrollTo(0, 0)
  }, [title, step])

  // Moving to a page in a closed topic opens it, so you can see where you are.
  const topic = project ? 'Built with Rust' : shown?.stage
  useEffect(() => {
    if (topic && closed.includes(topic)) setClosed(closed.filter((t) => t !== topic))
  }, [current])

  if (problem) {
    return (
      <div className="problem" role="alert">
        <h1>Rustic can't load the lessons</h1>
        <p>{problem}</p>
        <button className="primary" onClick={() => location.reload()}>Try again</button>
      </div>
    )
  }
  if (!shown) return <p className="problem">Loading lessons…</p>

  const at = lessons.indexOf(shown)
  const total = lessons.reduce((sum, l) => sum + l.exercises.length, 0)
  const passedCount = lessons.reduce((sum, l) => sum + finished(l), 0)
  const link = (id: string, label: string, extra?: React.ReactNode) => (
    <li key={id}>
      <a href={`#/${id}`} aria-current={id === current ? 'page' : undefined} onClick={() => setMenuOpen(false)}>
        {label}
        {extra}
      </a>
    </li>
  )

  const group = (name: string, list: React.ReactNode) => (
    <details key={name} open={!closed.includes(name)}>
      <summary
        onClick={(e) => {
          e.preventDefault() // React keeps track of what's open, not the browser
          setClosed(closed.includes(name) ? closed.filter((t) => t !== name) : [...closed, name])
        }}
      >
        <h2>{name}</h2>
      </summary>
      {list}
    </details>
  )

  return (
    <div className={folded ? 'app folded' : 'app'}>
      <header className="side">
        <div className="brand">
          <img src="/icon.svg" alt="" width="28" height="28" />
          <strong>Rustic</strong>
          <button className="menu" aria-expanded={menuOpen} onClick={() => setMenuOpen(!menuOpen)}>
            {menuOpen ? 'Close' : 'Lessons'}
          </button>
          <button className="fold" aria-expanded={!folded} aria-label="Lessons" title={folded ? 'Show lessons' : 'Hide lessons'} onClick={() => setFolded(!folded)}>
            ☰
          </button>
        </div>
        <nav className={menuOpen ? 'open' : ''} aria-label="Lessons and projects">
          <label className="progress">
            {passedCount} of {total} exercises done
            <progress value={passedCount} max={total} />
          </label>
          {[...new Set(lessons.map((l) => l.stage))].map((stage) =>
            group(
              stage,
              <ol>
                {lessons
                  .filter((l) => l.stage === stage)
                  .map((l) =>
                    link(
                      l.id,
                      l.title,
                      isDone(l) ? (
                        <span className="tick" aria-label="done">✓</span>
                      ) : finished(l) ? (
                        <small>{finished(l)}/{l.exercises.length}</small>
                      ) : (
                        l.project && <small>Project</small>
                      ),
                    ),
                  )}
              </ol>,
            ),
          )}
          {group('Built with Rust', <ul>{PROJECTS.map((p) => link(p.id, p.title, <small>{p.note}</small>))}</ul>)}
        </nav>
      </header>
      <main ref={main}>
        {project?.id === 'life' ? (
          <LifePage />
        ) : project?.id === 'seek' ? (
          <SeekPage />
        ) : (
          <LessonPage
            key={shown.id}
            lesson={shown}
            step={Math.min(Number(step) || 0, shown.exercises.length)}
            passed={passed}
            previous={lessons[at - 1]}
            next={lessons[at + 1] ?? PROJECTS[0]}
            onPassed={(key) => passed.includes(key) || setPassed([...passed, key])}
          />
        )}
      </main>
    </div>
  )
}
