import { useEffect, useState } from 'react'
import { useParams, Link } from 'react-router-dom'
import { api, Module } from '../api'

export default function ProjectPage() {
  const { id } = useParams<{ id: string }>()
  const [modules, setModules] = useState<Module[]>([])
  const [name, setName] = useState('')

  const load = () => { if (id) api.listModules(id).then(setModules) }
  useEffect(load, [id])

  const create = async () => {
    if (!name.trim() || !id) return
    await api.createModule(id, name.trim(), '')
    setName('')
    load()
  }

  const remove = async (moduleId: string) => {
    if (!confirm('Delete this module and all its cards?')) return
    await api.deleteModule(moduleId)
    load()
  }

  return (
    <div className="container">
      <Link to="/" className="back">← Projects</Link>
      <h1>Modules</h1>

      <div className="create-form">
        <input
          disabled={!name}
          placeholder="New module name..."
          value={name}
          onChange={e => setName(e.target.value)}
          onKeyDown={e => e.key === 'Enter' && create()}
        />
        <button onClick={create}>Add Module</button>
      </div>

      {modules.length === 0 ? (
        <p className="empty">No modules yet. Create one to start adding cards.</p>
      ) : (
        <div className="project-list">
          {modules.map(m => (
            <div key={m.id} className="project-card">
              <Link to={`/project/${id}/module/${m.id}`}>
                <h3>{m.name}</h3>
                <span className="badge">{m.card_count} cards</span>
              </Link>
              <button className="btn-danger" onClick={() => remove(m.id)}>✕</button>
            </div>
          ))}
        </div>
      )}
    </div>
  )
}
