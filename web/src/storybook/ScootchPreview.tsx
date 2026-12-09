import { createElement } from "react"
import { createRoot } from "react-dom/client"
import DevScootch from "scootch"
import { onCleanup, onMount } from "solid-js"

function mountScootch(container: HTMLDivElement) {
	onMount(() => {
		const root = createRoot(container)
		root.render(createElement(DevScootch, { layout: "panel" }))
		onCleanup(() => root.unmount())
	})
}

export function ScootchPreview() {
	return <div ref={mountScootch}></div>
}
