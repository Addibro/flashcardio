import { useEffect, useState, useCallback } from 'react'
import { useParams, useSearchParams, Link } from 'react-router-dom'
import { api, Card } from '../api'

const SESSION_SIZE = 5

const CELEBRATIONS = ['🎆', '🏆', '⚡', '🔥', '💥', '☢️', '🚀', '🎯', '💎', '🌟']

const FALLOUT_QUOTES = [
  "War. War never changes. But you? You just got smarter.",
  "In the wasteland of ignorance, knowledge is the ultimate weapon.",
  "They say the house always wins. Not today — you just cleared the deck.",
  "Patrolling the Mojave almost makes you wish for a nuclear winter. But acing flashcards? That's pure sunshine.",
  "Truth is… the game was rigged from the start. But you still won.",
  "You're S.P.E.C.I.A.L. — and now you've got the knowledge to prove it.",
  "Ain't that a kick in the head? You actually remembered everything.",
  "The wasteland doesn't care about your feelings. But your brain? It just leveled up.",
  "Tunnel Snakes rule! And so do you, for finishing that session.",
  "Another settlement needs your help. But first — you nailed every card.",
  "Degenerates like lazy studiers belong on a cross. Good thing you're not one of them.",
  "Nobody's dick is that long. Not even Long Dick Johnson. But your study streak? Legendary.",
]

export default function StudyPage() {
  const { id, moduleId } = useParams<{ id: string; moduleId: string }>()
  const [searchParams] = useSearchParams()
  const difficultyLevel = searchParams.get('difficulty_level') || undefined
  const [pool, setPool] = useState<Card[]>([])
  const [index, setIndex] = useState(0)
  const [flipped, setFlipped] = useState(false)
  const [done, setDone] = useState(false)
  const [noCards, setNoCards] = useState(false)
  const [celebration] = useState(() => ({
    icon: CELEBRATIONS[Math.floor(Math.random() * CELEBRATIONS.length)],
    quote: FALLOUT_QUOTES[Math.floor(Math.random() * FALLOUT_QUOTES.length)],
  }))

  useEffect(() => {
    if (moduleId) api.listCards(moduleId, { due: true, difficulty_level: difficultyLevel }).then(c => {
      if (c.length === 0) { setNoCards(true); return }
      // Take first SESSION_SIZE cards as the session pool
      setPool(c.slice(0, SESSION_SIZE))
    })
  }, [moduleId, difficultyLevel])

  const advance = useCallback((newPool: Card[]) => {
    if (newPool.length === 0) {
      setDone(true)
    } else {
      setIndex(i => (i >= newPool.length ? 0 : i))
    }
  }, [])

  const rate = async (quality: number) => {
    const card = pool[index]
    await api.reviewCard(card.id, quality)
    setFlipped(false)

    if (quality === 5) {
      // Easy — remove from session
      const newPool = pool.filter((_, i) => i !== index)
      setPool(newPool)
      // Adjust index: if we removed the last card, wrap to 0
      const nextIndex = index >= newPool.length ? 0 : index
      setIndex(nextIndex)
      advance(newPool)
    } else {
      // Again/Hard/Good — keep in pool, move to next
      const nextIndex = (index + 1) % pool.length
      setIndex(nextIndex)
    }
  }

  const card = pool[index]
  const backUrl = `/project/${id}/module/${moduleId}`

  return (
    <div className="container study">
      <Link to={backUrl} className="back">← Back</Link>
      <h1>🎓 Study{difficultyLevel ? ` (${difficultyLevel})` : ''}</h1>

      {noCards ? (
        <div className="done-msg">
          <p>✅ No cards due right now.</p>
          <Link to={backUrl}>Back to module</Link>
        </div>
      ) : done ? (
        <div className="done-msg celebration">
          <div className="celebration-icon">{celebration.icon}</div>
          <p className="celebration-title">Session Complete!</p>
          <p className="celebration-quote">"{celebration.quote}"</p>
          <Link to={backUrl} className="study-btn" style={{ marginTop: '1.5rem' }}>Back to module</Link>
        </div>
      ) : card && (
        <>
          <p className="progress">{pool.length} card{pool.length !== 1 ? 's' : ''} remaining</p>
          <div className="study-card" onClick={() => setFlipped(true)}>
            <div className="question">{card.question}</div>
            {flipped && <div className="answer">{card.answer}</div>}
            {!flipped && <p className="hint">Click to reveal answer</p>}
          </div>
          {flipped && (
            <div className="rating-buttons">
              <span>How well did you know this?</span>
              <div>
                {[
                  { q: 1, label: 'Again', cls: 'r-bad' },
                  { q: 3, label: 'Hard', cls: 'r-ok' },
                  { q: 4, label: 'Good', cls: 'r-good' },
                  { q: 5, label: 'Easy', cls: 'r-great' },
                ].map(b => (
                  <button key={b.q} className={b.cls} onClick={() => rate(b.q)}>{b.label}</button>
                ))}
              </div>
              <p className="rating-hint">Easy = mastered, removed from session</p>
            </div>
          )}
        </>
      )}
    </div>
  )
}
