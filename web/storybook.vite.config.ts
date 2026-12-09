import scootchNotes from "scootch/vite"
import { defineConfig } from "vite"

import { createSharedPlugins } from "./vite.shared"

export default defineConfig({
	plugins: [...createSharedPlugins(), scootchNotes()],
	resolve: {
		tsconfigPaths: true,
	},
	define: {
		"process.env": {},
	},
})
