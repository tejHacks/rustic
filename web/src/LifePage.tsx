import { useEffect, useRef, useState } from 'react'

const WIDTH = 160
const HEIGHT = 100

/** What projects/life/src/wasm.rs exports. Pointers are plain numbers here. */
type Exports = {
  memory: WebAssembly.Memory
  life_new(width: number, height: number): number
  life_free(life: number): void
  life_cells(life: number): number
  life_population(life: number): number
  life_tick(life: number): void
  life_toggle(life: number, x: number, y: number): void
  life_clear(life: number): void
  life_randomize(life: number, seed: number): void
}

/** One colour per age: newborn cells glow like hot metal, old ones turn to patina. */
const PALETTE = Uint32Array.from({ length: 256 }, (_, age) => {
  if (age === 0) return 0
  const mix = Math.min(1, Math.log2(age) / 6)
  const [r, g, b] = [[255, 47], [138, 150], [61, 136]].map(([from, to]) => Math.round(from + (to - from) * mix))
  return (255 << 24) | (b << 16) | (g << 8) | r
})

export function LifePage() {
  const canvas = useRef<HTMLCanvasElement>(null)
  const game = useRef<{ rust: Exports; life: number }>(undefined)
  const lastCell = useRef('')
  const [playing, setPlaying] = useState(() => !matchMedia('(prefers-reduced-motion: reduce)').matches)
  const [speed, setSpeed] = useState(15)
  const [stats, setStats] = useState({ generation: 0, alive: 0 })
  const [ready, setReady] = useState(false)
  const [problem, setProblem] = useState('')

  function draw(change: (generation: number) => number) {
    const context = canvas.current?.getContext('2d')
    if (!game.current || !context) return
    const { rust, life } = game.current
    // Read the cells where Rust keeps them. The pointer moves after each tick.
    const cells = new Uint8Array(rust.memory.buffer, rust.life_cells(life), WIDTH * HEIGHT)
    const image = context.createImageData(WIDTH, HEIGHT)
    const pixels = new Uint32Array(image.data.buffer)
    cells.forEach((age, i) => (pixels[i] = PALETTE[age]))
    context.putImageData(image, 0, 0)
    const alive = rust.life_population(life)
    setStats((s) => ({ generation: change(s.generation), alive }))
  }

  useEffect(() => {
    let closed = false
    WebAssembly.instantiateStreaming(fetch('/life.wasm')).then(
      ({ instance }) => {
        if (closed) return
        const rust = instance.exports as unknown as Exports
        const life = rust.life_new(WIDTH, HEIGHT)
        rust.life_randomize(life, Date.now() >>> 0)
        game.current = { rust, life }
        draw(() => 0)
        setReady(true)
      },
      () => setProblem("The WebAssembly file didn't load. Run npm run build in the web folder."),
    )
    return () => {
      closed = true
      if (game.current) game.current.rust.life_free(game.current.life)
      game.current = undefined
    }
  }, [])

  useEffect(() => {
    if (!playing || !ready) return
    let frame = 0
    let last = performance.now()
    const step = (now: number) => {
      if (now - last >= 1000 / speed) {
        last = now
        tick()
      }
      frame = requestAnimationFrame(step)
    }
    frame = requestAnimationFrame(step)
    return () => cancelAnimationFrame(frame)
  }, [playing, ready, speed])

  function tick() {
    if (!game.current) return
    game.current.rust.life_tick(game.current.life)
    draw((g) => g + 1)
  }

  function restart(action: 'life_clear' | 'life_randomize') {
    if (!game.current) return
    game.current.rust[action](game.current.life, Date.now() >>> 0)
    if (action === 'life_clear') setPlaying(false)
    draw(() => 0)
  }

  function paint(e: React.PointerEvent<HTMLCanvasElement>) {
    if (!game.current || !(e.buttons & 1)) return
    const box = e.currentTarget.getBoundingClientRect()
    const x = Math.floor(((e.clientX - box.left) / box.width) * WIDTH)
    const y = Math.floor(((e.clientY - box.top) / box.height) * HEIGHT)
    if (x < 0 || y < 0 || lastCell.current === `${x},${y}`) return
    lastCell.current = `${x},${y}`
    game.current.rust.life_toggle(game.current.life, x, y)
    draw((g) => g)
  }

  return (
    <div className="project">
      <h1>Life</h1>
      <p>
        Conway's Game of Life, written in Rust and compiled to WebAssembly. A cell lives on with two or three neighbours,
        and an empty spot with exactly three comes alive. Draw on the board to add cells.
      </p>
      {problem && <p className="error" role="alert">{problem}</p>}
      <div className="bar">
        <button className="primary" disabled={!ready} onClick={() => setPlaying(!playing)}>{playing ? 'Pause' : 'Play'}</button>
        <button disabled={!ready || playing} onClick={tick}>Next step</button>
        <button disabled={!ready} onClick={() => restart('life_randomize')}>Shuffle</button>
        <button disabled={!ready} onClick={() => restart('life_clear')}>Clear</button>
        <label>
          Speed <input type="range" min="1" max="60" value={speed} onChange={(e) => setSpeed(Number(e.target.value))} />
        </label>
        <span className="stats">Generation {stats.generation} · {stats.alive} alive</span>
      </div>
      <canvas
        ref={canvas}
        width={WIDTH}
        height={HEIGHT}
        role="img"
        aria-label="Game of Life board"
        onPointerDown={(e) => {
          lastCell.current = ''
          e.currentTarget.setPointerCapture(e.pointerId)
          paint(e)
        }}
        onPointerMove={paint}
      />
      <p className="legend"><i className="new" /> just born <i className="old" /> long lived</p>
      <h2>How it works</h2>
      <p>
        React never copies the board. It gets a pointer from Rust and reads the cells straight out of WebAssembly memory
        on every frame. The code is in <code>projects/life</code>, and it builds on{' '}
        <a href="#/09-structs">structs</a>, <a href="#/18-iterators">iterators</a> and <a href="#/29-unsafe">unsafe</a>.
      </p>
    </div>
  )
}
