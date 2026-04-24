const BASE = '/api';

export interface DifficultyConfig {
  easy: number;
  medium: number;
  hard: number;
}

export async function fetchJson<T>(path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(`${BASE}${path}`, init);
  if (!res.ok) throw new Error(await res.text());
  if (res.status === 204) return undefined as T;
  return res.json();
}

export const api = {
  // Projects
  listProjects: () => fetchJson<Project[]>('/projects'),
  createProject: (name: string, description: string) =>
    fetchJson<{ id: string }>('/projects', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ name, description }),
    }),
  deleteProject: (id: string) =>
    fetchJson<void>(`/projects/${id}`, { method: 'DELETE' }),

  // Modules
  listModules: (projectId: string) => fetchJson<Module[]>(`/projects/${projectId}/modules`),
  createModule: (projectId: string, name: string, description: string) =>
    fetchJson<{ id: string }>(`/projects/${projectId}/modules`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ name, description }),
    }),
  deleteModule: (id: string) =>
    fetchJson<void>(`/modules/${id}`, { method: 'DELETE' }),

  // Upload & Cards (scoped to modules)
  uploadDocument: (moduleId: string, file: File, difficulty?: DifficultyConfig) => {
    const form = new FormData();
    form.append('file', file);
    if (difficulty) form.append('difficulty', JSON.stringify(difficulty));
    return fetchJson<{ document_id: string; cards_generated: number }>(
      `/modules/${moduleId}/upload`,
      { method: 'POST', body: form },
    );
  },
  listCards: (moduleId: string, opts?: { due?: boolean; difficulty_level?: string }) => {
    const params = new URLSearchParams();
    if (opts?.due) params.set('due', 'true');
    if (opts?.difficulty_level) params.set('difficulty_level', opts.difficulty_level);
    const qs = params.toString();
    return fetchJson<Card[]>(`/modules/${moduleId}/cards${qs ? `?${qs}` : ''}`);
  },

  // Card operations
  updateCard: (id: string, question: string, answer: string) =>
    fetchJson<void>(`/cards/${id}`, {
      method: 'PUT',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ question, answer }),
    }),
  deleteCard: (id: string) =>
    fetchJson<void>(`/cards/${id}`, { method: 'DELETE' }),
  reviewCard: (id: string, quality: number) =>
    fetchJson<void>(`/cards/${id}/review`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ quality }),
    }),
};

export interface Project {
  id: string;
  name: string;
  description: string;
  module_count: number;
  card_count: number;
  created_at: string;
}

export interface Module {
  id: string;
  name: string;
  description: string;
  card_count: number;
  created_at: string;
}

export interface Card {
  id: string;
  question: string;
  answer: string;
  difficulty_level: string;
  difficulty: number;
  next_review_at: string | null;
  ease_factor: number;
  interval: number;
  reps: number;
  created_at: string;
}
