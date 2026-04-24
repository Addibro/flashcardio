import { useEffect, useState, useRef } from 'react'
import { useParams, Link } from 'react-router-dom'
import { api, Card, DifficultyConfig } from '../api'

const PHASES = [
  { label: 'Extracting text...', at: 0 },
  { label: 'Sending to LLM...', at: 8 },
  { label: 'Generating easy cards...', at: 15 },
  { label: 'Generating medium cards...', at: 35 },
  { label: 'Generating hard cards...', at: 55 },
  { label: 'Almost there...', at: 80 },
]

export default function ModulePage() {
  const { id, moduleId } = useParams<{ id: string; moduleId: string }>()
  const [cards, setCards] = useState<Card[]>([])
  const [uploading, setUploading] = useState(false)
  const [status, setStatus] = useState('')
  const [progress, setProgress] = useState(0)
  const [elapsed, setElapsed] = useState(0)
  const [showConfig, setShowConfig] = useState(false)
  const [expanded, setExpanded] = useState<string | null>(null)
  const [config, setConfig] = useState<DifficultyConfig>({ easy: 5, medium: 5, hard: 5 })
  const fileRef = useRef<HTMLInputElement>(null)
  const timerRef = useRef<ReturnType<typeof setInterval>>()

  const load = () => { if (moduleId) api.listCards(moduleId).then(setCards) }
  useEffect(load, [moduleId])

  useEffect(() => {
    if (uploading) {
      const start = Date.now()
      setElapsed(0); setProgress(0)
      timerRef.current = setInterval(() => {
        const secs = Math.floor((Date.now() - start) / 1000)
        setElapsed(secs)
        setProgress(Math.min(90, 8 + (82 * (1 - Math.exp(-secs / 60)))))
      }, 500)
    } else { if (timerRef.current) clearInterval(timerRef.current) }
    return () => { if (timerRef.current) clearInterval(timerRef.current) }
  }, [uploading])

  const currentPhase = PHASES.filter(p => p.at <= progress).pop()?.label || ''

  const upload = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0]
    if (!file || !moduleId) return
    setUploading(true); setStatus('')
    try {
      const res = await api.uploadDocument(moduleId, file, config)
      setProgress(100)
      setStatus(`✓ Generated ${res.cards_generated} cards!`)
      load()
    } catch (err) { setStatus(`Error: ${err}`) }
    finally { setUploading(false); if (fileRef.current) fileRef.current.value = '' }
  }

  const remove = async (cardId: string) => { await api.deleteCard(cardId); load() }

  const levelColor = (l: string) =>
    l === 'easy' ? 'var(--green)' : l === 'hard' ? 'var(--red)' : 'var(--orange)'
  const formatTime = (s: number) => `${Math.floor(s / 60)}:${(s % 60).toString().padStart(2, '0')}`

  const grouped = { easy: cards.filter(c => c.difficulty_level === 'easy'), medium: cards.filter(c => c.difficulty_level === 'medium'), hard: cards.filter(c => c.difficulty_level === 'hard') }
  const dueCount = cards.filter(c => !c.next_review_at || new Date(c.next_review_at) <= new Date()).length

  return (
    <div className="container">
      <Link to={`/project/${id}`} className="back">← Modules</Link>
      <h1>Cards</h1>

      <div className="upload-area">
        <div className="upload-row">
          <label className={`upload-btn ${uploading ? 'disabled' : ''}`}>
            {uploading ? '⏳ Generating...' : '📄 Upload Document'}
            <input ref={fileRef} type="file" accept=".txt,.md,.csv,.json,.pdf" onChange={upload} disabled={uploading} hidden />
          </label>
          <button className="config-toggle" onClick={() => setShowConfig(!showConfig)}>
            ⚙️ {showConfig ? 'Hide' : 'Config'}
          </button>
        </div>
        {showConfig && (
          <div className="difficulty-config">
            {(['easy', 'medium', 'hard'] as const).map(level => (
              <label key={level} className="config-field">
                <span className="config-label" style={{ color: levelColor(level) }}>{level.charAt(0).toUpperCase() + level.slice(1)}</span>
                <input type="number" min={0} max={50} value={config[level]}
                  onChange={e => setConfig({ ...config, [level]: parseInt(e.target.value) || 0 })} />
              </label>
            ))}
          </div>
        )}
        {uploading && (
          <div className="progress-container">
            <div className="progress-bar"><div className="progress-fill" style={{ width: `${progress}%` }} /></div>
            <div className="progress-info">
              <span className="progress-phase">{currentPhase}</span>
              <span className="progress-time">{formatTime(elapsed)}</span>
            </div>
          </div>
        )}
        {!uploading && status && (
          <p className={`status ${status.startsWith('✓') ? 'status-success' : status.startsWith('Error') ? 'status-error' : ''}`}>{status}</p>
        )}
      </div>

      {cards.length > 0 ? (
        <>
          <div className="card-summary">
            <div className="summary-header">
              <span>{cards.length} cards total · {dueCount} due</span>
              <Link to={`/project/${id}/module/${moduleId}/study`} className="study-btn">🎓 Study Due Cards</Link>
            </div>

            {(['easy', 'medium', 'hard'] as const).map(level => {
              const levelCards = grouped[level]
              if (levelCards.length === 0) return null
              const isOpen = expanded === level
              return (
                <div key={level} className="card-section">
                  <button className="section-header" onClick={() => setExpanded(isOpen ? null : level)}>
                    <div className="section-left">
                      <span className="level-dot" style={{ background: levelColor(level) }} />
                      <span className="section-title">{level.charAt(0).toUpperCase() + level.slice(1)}</span>
                      <span className="section-count">{levelCards.length}</span>
                    </div>
                    <div className="section-right">
                      <Link to={`/project/${id}/module/${moduleId}/study?difficulty_level=${level}`}
                        className="section-study" onClick={e => e.stopPropagation()}>Study</Link>
                      <span className={`chevron ${isOpen ? 'open' : ''}`}>›</span>
                    </div>
                  </button>
                  {isOpen && (
                    <div className="section-cards">
                      {levelCards.map(c => (
                        <div key={c.id} className="flashcard-item">
                          <div>
                            <strong>Q:</strong> {c.question}<br />
                            <strong>A:</strong> {c.answer}
                          </div>
                          <button className="btn-danger" onClick={() => remove(c.id)}>✕</button>
                        </div>
                      ))}
                    </div>
                  )}
                </div>
              )
            })}
          </div>
        </>
      ) : (
        <p className="empty">No cards yet. Upload a document to generate flashcards.</p>
      )}
    </div>
  )
}
