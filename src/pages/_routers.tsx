import { createBrowserRouter } from 'react-router'

import Layout from './_layout'

export const router = createBrowserRouter([
  {
    path: '/',
    Component: Layout,
  },
])
