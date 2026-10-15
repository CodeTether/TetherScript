/** Metadata only; downloadable .tether files are the canonical example sources. */
export const examples = {
  ownership: {
    description: 'Read a list without moving it, then transfer ownership explicitly. Scalars remain Copy.',
    output: 'items: 3\nowned: 3',
  },
  async: {
    description: 'Spawn lazy cooperative tasks, then join their results. No threads or Tokio required.',
    output: 'joined: 4,6',
  },
  filesystem: {
    description: 'Read a file through the granted fs capability. Run from the site directory with --grant-fs examples.',
    output: 'Hello from a granted directory!',
  },
};