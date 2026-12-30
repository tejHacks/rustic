import { useEffect, useRef, useState, useSyncExternalStore } from 'react'
import { getLessons, type Lesson } from './api'
import { LessonPage } from './LessonPage'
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
  const [done, setDone] = useStored<string[]>('rustic:done', [])
  const [menuOpen, setMenuOpen] = useState(false)
  const main = useRef<HTMLElement>(null)
  const page = useHash()

  useEffect(() => {
    getLessons().then(setLessons, (e: Error) => setProblem(e.message))
  }, [])

  const project = PROJECTS.find((p) => p.id === page)
  // With no address, carry on from the first lesson that hasn't been run.
  const lesson = lessons.find((l) => l.id === page) ?? lessons.find((l) => !done.includes(l.id)) ?? lessons[0]
  const [opened, setOpened] = useState<string>()
  if (!page && lesson && !opened) setOpened(lesson.id) // so finishing a lesson doesn't jump ahead
  const shown = page ? lesson : (lessons.find((l) => l.id === opened) ?? lesson)
  const current = project?.id ?? shown?.id
  const title = project?.title ?? shown?.title

  useEffect(() => {
    if (title) document.title = `${title} · Rustic`
    main.current?.scrollTo(0, 0)
  }, [title])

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
  const finished = lessons.filter((l) => done.includes(l.id)).length
  const link = (id: string, label: string, extra?: React.ReactNode) => (
    <li key={id}>
      <a href={`#/${id}`} aria-current={id === current ? 'page' : undefined} onClick={() => setMenuOpen(false)}>
        {label}
        {extra}
      </a>
    </li>
  )

  return (
    <div className="app">
      <header className="side">
        <div className="brand">
          <img src="/icon.svg" alt="" width="28" height="28" />
          <strong>Rustic</strong>
          <button className="menu" aria-expanded={menuOpen} onClick={() => setMenuOpen(!menuOpen)}>
            {menuOpen ? 'Close' : 'Lessons'}
          </button>
        </div>
        <nav className={menuOpen ? 'open' : ''} aria-label="Lessons and projects">
          <label className="progress">
            {finished} of {lessons.length} lessons run
            <progress value={finished} max={lessons.length} />
          </label>
          {[...new Set(lessons.map((l) => l.stage))].map((stage) => (
            <section key={stage}>
              <h2>{stage}</h2>
              <ol>
                {lessons
                  .filter((l) => l.stage === stage)
                  .map((l) => link(l.id, l.title, done.includes(l.id) && <span className="tick" aria-label="done">✓</span>))}
              </ol>
            </section>
          ))}
          <section>
            <h2>Projects</h2>
            <ul>{PROJECTS.map((p) => link(p.id, p.title, <small>{p.note}</small>))}</ul>
          </section>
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
            number={at + 1}
            previous={lessons[at - 1]}
            next={lessons[at + 1] ?? PROJECTS[0]}
            onDone={() => done.includes(shown.id) || setDone([...done, shown.id])}
          />
        )}
      </main>
    </div>
  )
}
