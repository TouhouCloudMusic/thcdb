import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import { createMemo, Show } from "solid-js"

import { DropdownMenu } from "~/component/atomic"
import { ArtistCredit } from "~/component/display/credit"
import { getPreferredLocalizedTitle } from "~/domain/localized_title"
import { colors, lineHeights, fontSizes } from "~/style/tokens.stylex"
import * as typography from "~/style/typography"
import { assertContext } from "~/utils/solid/assertContext"
import { EntityDetailHeading } from "~/view/entity/EntityDetailHeading"

import { ReleaseInfoPageContext } from "../context"

const styles = stylex.create({
	subtitle: {
		overflowWrap: "break-word",
		fontSize: fontSizes.lg,
		lineHeight: lineHeights.lg,
		color: colors.textTertiary,
	},
	artists: { whiteSpace: "pre-wrap" },
	artistLink: {
		color: "inherit",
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
})

export function ReleaseInfoTitleAndArtist() {
	const { t } = useLingui()
	const ctx = assertContext(ReleaseInfoPageContext)
	const params = () => ({ id: ctx.release.id.toString() })

	const preferredLocalizedTitle = createMemo(() =>
		getPreferredLocalizedTitle(ctx.release.localized_titles),
	)

	return (
		<div>
			<div>
				<EntityDetailHeading
					title={ctx.release.title}
					menuItems={
						<>
							<DropdownMenu.LinkItem
								to="/release/$id/edit"
								params={params()}
							>
								{t`Edit information`}
							</DropdownMenu.LinkItem>
							<DropdownMenu.LinkItem
								to="/release/$id/image-upload"
								params={params()}
							>
								{t`Upload cover art`}
							</DropdownMenu.LinkItem>
						</>
					}
				/>

				<Show when={preferredLocalizedTitle()}>
					<p {...stylex.attrs(styles.subtitle)}>
						{preferredLocalizedTitle()!.title}
					</p>
				</Show>
			</div>
			<div
				{...stylex.attrs(
					typography.heading.xs,
					typography.heading.subtle,
					styles.artists,
				)}
			>
				<ArtistCredit
					artists={ctx.release.artists}
					styles={styles.artistLink}
				/>
			</div>
		</div>
	)
}
