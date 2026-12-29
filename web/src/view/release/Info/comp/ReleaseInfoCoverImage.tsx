import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import { Match, Switch } from "solid-js"

import { Image } from "~/component/image"
import { palette } from "~/style/color/palette.stylex"
import { colors, lineHeights, fontSizes, px } from "~/style/tokens.stylex"
import { assertContext } from "~/utils/solid/assertContext"

import { ReleaseInfoPageContext } from "../context"

const styles = stylex.create({
	cover: {
		isolation: "isolate",
		aspectRatio: "1 / 1",
		width: "100%",
		overflow: "hidden",
		backgroundColor: colors.backgroundSecondary,
		maxWidth: { default: null, "@media (min-width: 40rem)": px[256] },
	},
	placeholder: {
		display: "flex",
		width: "100%",
		height: "100%",
		alignItems: "center",
		justifyContent: "center",
		backgroundColor: palette.slate[100],
	},
	placeholderText: {
		fontSize: fontSizes.sm,
		lineHeight: lineHeights.sm,
		color: palette.slate[500],
	},
	image: { width: "100%", height: "100%", objectFit: "cover" },
})

export function ReleaseInfoCoverImage() {
	const { t } = useLingui()
	const ctx = assertContext(ReleaseInfoPageContext)

	return (
		<Image.Root
			url={ctx.release.cover_art_url}
			size={9}
		>
			<div {...stylex.attrs(styles.cover)}>
				<Image.Fallback>
					{(state) => (
						<Switch>
							<Match when={state === Image.State.Error}>
								<Image.FallbackWithRetry state={state} />
							</Match>
							<Match when={state === Image.State.Missing}>
								<div {...stylex.attrs(styles.placeholder)}>
									<span
										{...stylex.attrs(styles.placeholderText)}
									>{t`No cover art`}</span>
								</div>
							</Match>
							<Match when={state === Image.State.Loading}>
								<div {...stylex.attrs(styles.placeholder)}></div>
							</Match>
						</Switch>
					)}
				</Image.Fallback>
				<Image.Img
					alt={ctx.release.title}
					styles={styles.image}
				/>
			</div>
		</Image.Root>
	)
}
