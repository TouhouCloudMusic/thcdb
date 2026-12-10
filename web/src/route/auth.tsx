import * as stylex from "@stylexjs/stylex"
import { createFileRoute, Outlet } from "@tanstack/solid-router"

import { PageLayout } from "~/layout/PageLayout"
import { colors, lineHeights, fontSizes, px } from "~/style/tokens.stylex"
import { NotSignedIn } from "~/view/auth/component/Guard"

const styles = stylex.create({
	page: {
		paddingInline: { default: px[16], "@media (min-width: 40rem)": px[24] },
		paddingBottom: { default: px[32], "@media (min-width: 40rem)": px[64] },
		paddingTop: {
			default: px[32],
			"@media (min-width: 40rem)": px[80],
			"@media (max-height:40rem)": px[32],
		},
	},
	content: {
		display: "flex",
		flexDirection: "column",
		gap: px[16],
		marginInline: "auto",
		width: "100%",
		maxWidth: px[400],
	},
	brand: {
		display: "flex",
		alignItems: "center",
		gap: px[12],
	},
	logo: { width: px[32], height: px[32] },
	brandName: {
		fontSize: fontSizes.sm,
		lineHeight: lineHeights.sm,
		color: colors.textSecondary,
	},
})

export const Route = createFileRoute("/auth")({
	component: RouteComponent,
})

function RouteComponent() {
	return (
		<PageLayout styles={styles.page}>
			<div {...stylex.attrs(styles.content)}>
				<div {...stylex.attrs(styles.brand)}>
					<img
						src="/logo.svg"
						alt=""
						{...stylex.attrs(styles.logo)}
					/>
					<span {...stylex.attrs(styles.brandName)}>Touhou Cloud DB</span>
				</div>
				<NotSignedIn>
					<Outlet />
				</NotSignedIn>
			</div>
		</PageLayout>
	)
}
