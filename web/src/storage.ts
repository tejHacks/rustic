import { useState } from 'react'

/** State that survives a reload. Falls back to memory if storage is blocked. */
export function useStored<T>(key: string, initial: T) {
  const [value, setValue] = useState<T>(() => {
    try {
      return JSON.parse(localStorage.getItem(key) ?? '') as T
    } catch {
      return initial
    }
  })
  const save = (next: T) => {
    setValue(next)
    try {
      localStorage.setItem(key, JSON.stringify(next))
    } catch {
      // Private windows can refuse storage. The page still works.
    }
  }
  return [value, save] as const
}
