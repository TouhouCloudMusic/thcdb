import * as stylex from "@stylexjs/stylex"
import { Link } from "@tanstack/solid-router"
import { createMemo, For, Show } from "solid-js"

import type { Release } from "~/hey-api"
import { colors, fontSizes, px } from "~/style/tokens.stylex"

const styles = stylex.create({
	credits: {
		display: "grid",
		gridTemplateColumns: {
			default: "repeat(1, minmax(0, 1fr))",
			"@media (min-width: 64rem)": "repeat(2, minmax(0, 1fr))",
		},
		columnGap: px[32],
	},
	credit: { paddingBlock: px[8] },
	artist: {
		color: colors.textPrimary,
		textUnderlineOffset: "4px",
		transitionProperty:
			"color, background-color, border-color, outline-color, text-decoration-color, fill, stroke",
		transitionTimingFunction: "cubic-bezier(0.4, 0, 0.2, 1)",
		transitionDuration: "150ms",
		textDecorationLine: {
			default: null,
			":hover": { default: null, "@media (hover: hover)": "underline" },
		},
	},
	role: {
		marginTop: px[4],
		fontSize: fontSizes.sm,
		lineHeight: 1.625,
		letterSpacing: "0.05em",
		color: colors.textTertiary,
	},
})

type ReleaseInfoCreditsProps = { credits?: Release["credits"] | null }

export function ReleaseInfoCredits(props: ReleaseInfoCreditsProps) {
	const credits = createMemo(
		() => props.credits?.filter((credit) => credit.on === null) ?? [],
	)

	return (
		<Show when={credits().length > 0}>
			<ul {...stylex.attrs(styles.credits)}>
				<For each={credits()}>
					{(credit) => (
						<li {...stylex.attrs(styles.credit)}>
							<div>
								<Link
									to="/artist/$id"
									params={{ id: credit.artist.id.toString() }}
									{...stylex.attrs(styles.artist)}
								>
									{credit.artist.name}
								</Link>
							</div>
							<div {...stylex.attrs(styles.role)}>{credit.role.name}</div>
						</li>
					)}
				</For>
			</ul>
		</Show>
	)
}
