import { useEffect, useState } from 'react'
import { Link } from 'react-router-dom'
import { api, Project } from './api'
import './styles.css'

export default function App() {
  const [projects, setProjects] = useState<Project[]>([])
  const [name, setName] = useState('')
  const [loading, setLoading] = useState(true)

  const load = () => api.listProjects().then(setProjects).finally(() => setLoading(false))
  useEffect(() => { load() }, [])

  const create = async () => {
    if (!name.trim()) return
    await api.createProject(name.trim(), '')
    setName('')
    load()
  }

  const remove = async (id: string) => {
    if (!confirm('Delete this project and all its cards?')) return
    await api.deleteProject(id)
    load()
  }

  return (
    <div className="container">
      <h1>📚 Flashcards</h1>
      <div className="create-form">
        <input
          placeholder="New project name..."
          disabled={!name}
          value={name}
          onChange={e => setName(e.target.value)}
          onKeyDown={e => e.key === 'Enter' && create()}
        />
        <button onClick={create}>Create</button>
      </div>
      {loading ? <p>Loading...</p> : projects.length === 0 ? (
        <p className="empty">No projects yet. Create one above!</p>
      ) : (
        <div className="project-list">
          {projects.map(p => (
            <div key={p.id} className="project-card">
              <Link to={`/project/${p.id}`}>
                <h3>{p.name}</h3>
                <span className="badge">{p.module_count} modules · {p.card_count} cards</span>
              </Link>
              <button className="btn-danger" onClick={() => remove(p.id)}>✕</button>
            </div>
          ))}
        </div>
      )}
    </div>
  )
}
