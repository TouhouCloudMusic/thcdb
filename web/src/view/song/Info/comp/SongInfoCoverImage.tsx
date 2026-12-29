import * as stylex from "@stylexjs/stylex"
import { Match, Switch } from "solid-js"

/* @refresh skip */
import { Image } from "~/component/image"
import { palette } from "~/style/color/palette.stylex"
import { px } from "~/style/tokens.stylex"
import { assertContext } from "~/utils/solid/assertContext"

import { SongInfoPageContext } from ".."

const styles = stylex.create({
	cover: {
		isolation: "isolate",
		aspectRatio: "1 / 1",
		width: "100%",
		overflow: "hidden",
		backgroundColor: palette.slate[100],
		maxWidth: {
			default: null,
			"@media (min-width: 40rem)": px[256],
		},
	},
	imagePlaceholder: {
		width: "100%",
		height: "100%",
		backgroundColor: palette.slate[100],
	},
	image: {
		width: "100%",
		height: "100%",
		objectFit: "cover",
	},
})

export function SongInfoCoverImage() {
	const context = assertContext(SongInfoPageContext)
	return (
		<Image.Root
			url={context.song.releases?.[0]?.cover_art_url}
			size={9}
		>
			<div {...stylex.attrs(styles.cover)}>
				<Image.Fallback>
					{(state) => (
						<Switch
							fallback={<div {...stylex.attrs(styles.imagePlaceholder)}></div>}
						>
							<Match when={state === Image.State.Error}>
								<Image.FallbackWithRetry state={state} />
							</Match>
						</Switch>
					)}
				</Image.Fallback>
				<Image.Img styles={[styles.image]} />
			</div>
		</Image.Root>
	)
}
