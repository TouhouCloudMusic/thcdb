import { getInput, setInput } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import { batch, Show } from "solid-js"

import { Button } from "~/component/atomic/button"
import { px } from "~/style/tokens.stylex"

import type { publishedTrackList } from "../load"
import type { ReleaseFormStore } from "./types"

const styles = stylex.create({
	loadTracks: { whiteSpace: "normal", height: "auto", paddingBlock: px[8] },
})

type Props = {
	of: ReleaseFormStore
	published: ReturnType<typeof publishedTrackList>
	onLoad: () => void
}

export function TrackListConflict(props: Props) {
	const { t } = useLingui()
	const loadTracks = () => {
		const published = props.published
		if (!published) return

		const hasContent =
			getInput(props.of, { path: ["data", "discs"] }).length > 0
			|| getInput(props.of, { path: ["data", "tracks"] }).length > 0
			|| getInput(props.of, { path: ["data", "credits"] }).length > 0
		if (
			hasContent
			&& !globalThis.confirm(
				t`Replace the current discs, tracks, and credits with the published versions? Your edits to these fields will be lost.`,
			)
		)
			return

		batch(() => {
			setInput(props.of, { path: ["data", "discs"], input: published.discs })
			setInput(props.of, { path: ["data", "tracks"], input: published.tracks })
			setInput(props.of, {
				path: ["data", "credits"],
				input: published.credits,
			})
			props.onLoad()
		})
	}

	return (
		<Show when={props.published}>
			<Button
				type="button"
				appearance="outline"
				tone="gray"
				size="sm"
				styles={styles.loadTracks}
				onClick={loadTracks}
			>{t`Load published track list for editing`}</Button>
		</Show>
	)
}
