import React from 'react'
import ReactDOM from 'react-dom/client'
import { BrowserRouter, Routes, Route } from 'react-router-dom'
import App from './App'
import ProjectPage from './pages/ProjectPage'
import ModulePage from './pages/ModulePage'
import StudyPage from './pages/StudyPage'

ReactDOM.createRoot(document.getElementById('root')!).render(
  <React.StrictMode>
    <BrowserRouter>
      <Routes>
        <Route path="/" element={<App />} />
        <Route path="/project/:id" element={<ProjectPage />} />
        <Route path="/project/:id/module/:moduleId" element={<ModulePage />} />
        <Route path="/project/:id/module/:moduleId/study" element={<StudyPage />} />
      </Routes>
    </BrowserRouter>
  </React.StrictMode>,
)
