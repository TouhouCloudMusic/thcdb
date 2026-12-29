import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import { Link } from "@tanstack/solid-router"
import { For, Match, Switch } from "solid-js"

import { Image } from "~/component/image"
import { palette } from "~/style/color/palette.stylex"
import { link } from "~/style/link"
import { colors, lineHeights, fontSizes, px } from "~/style/tokens.stylex"

const styles = stylex.create({
	release: { display: "flex", flexDirection: "column", gap: px[8] },
	cover: { aspectRatio: "1 / 1", overflow: "hidden" },
	image: { height: "100%", width: "100%", objectFit: "cover" },
	fallback: {
		display: "flex",
		height: "100%",
		width: "100%",
		alignItems: "center",
		justifyContent: "center",
		backgroundColor: palette.slate[200],
	},
	fallbackLabel: {
		fontSize: fontSizes.sm,
		lineHeight: lineHeights.sm,
		color: palette.slate[500],
	},
	title: { textAlign: "center" },
	titleText: {
		overflow: "hidden",
		display: "-webkit-box",
		WebkitBoxOrient: "vertical",
		WebkitLineClamp: 2,
		fontSize: fontSizes.sm,
		lineHeight: lineHeights.sm,
		color: colors.textPrimary,
		textUnderlineOffset: "4px",
		textDecorationLine: {
			default: null,
			":hover": { default: null, "@media (hover: hover)": "underline" },
		},
	},
	cardLink: { textDecorationLine: "none" },
})

export type ReleaseCoverWallProps = {
	releases: ReleaseCoverWallRelease[]
}

type ReleaseCoverWallRelease = {
	id: number
	title: string
	cover_art_url?: string | null | undefined
}

export function ReleaseCoverWall(props: ReleaseCoverWallProps) {
	const { t } = useLingui()
	return (
		<For each={props.releases}>
			{(release) => (
				<Link
					to="/release/$id"
					params={{ id: release.id.toString() }}
					aria-label={release.title}
					class={stylex.attrs(link.base, styles.release, styles.cardLink).class}
				>
					<div {...stylex.attrs(styles.cover)}>
						<Image.Root
							url={release.cover_art_url}
							size={9}
						>
							<Image.Img
								alt={release.title}
								styles={styles.image}
							/>
							<Image.Fallback>
								{(state) => (
									<div {...stylex.attrs(styles.fallback)}>
										<span {...stylex.attrs(styles.fallbackLabel)}>
											<Switch>
												<Match when={state === Image.State.Error}>
													{t`Failed to load image`}
												</Match>
												<Match when={state === Image.State.Missing}>
													{t`No cover art`}
												</Match>
											</Switch>
										</span>
									</div>
								)}
							</Image.Fallback>
						</Image.Root>
					</div>
					<div {...stylex.attrs(styles.title)}>
						<p {...stylex.attrs(styles.titleText)}>{release.title}</p>
					</div>
				</Link>
			)}
		</For>
	)
}
