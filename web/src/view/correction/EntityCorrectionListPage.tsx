import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import { useQuery } from "@tanstack/solid-query"
import { Link } from "@tanstack/solid-router"

import { entityPath } from "~/domain/entity/path"
import { entityCorrectionsOptions } from "~/hey-api/@tanstack/solid-query.gen"
import { PageLayout } from "~/layout/PageLayout"
import { link } from "~/style/link"
import { colors, lineHeights, fontSizes, px } from "~/style/tokens.stylex"

import { CorrectionHistorySection } from "./CorrectionHistorySection"
import { entityDetailRoute, entityEditRoute } from "./entityMap"
import type { EntityDetailType } from "./entityMap"

const styles = stylex.create({
	pageLayout: {
		paddingTop: px[32],
		paddingRight: px[32],
		paddingBottom: px[32],
		paddingLeft: px[32],
	},
	root: { display: "flex", flexDirection: "column", gap: px[24] },
	header: {
		display: "flex",
		flexDirection: "column",
		flexWrap: "wrap",
		alignItems: "flex-start",
		justifyContent: "space-between",
		gap: px[8],
	},
	description: {
		fontSize: fontSizes.sm,
		lineHeight: lineHeights.sm,
		color: colors.textTertiary,
	},
	title: {
		fontSize: fontSizes["2xl"],
		lineHeight: lineHeights["2xl"],
		fontWeight: 300,
		letterSpacing: "-0.025em",
		color: colors.textPrimary,
	},
	actions: {
		display: "flex",
		gap: px[8],
		fontSize: fontSizes.sm,
		lineHeight: lineHeights.sm,
	},
})

type EntityCorrectionListPageProps = {
	entityType: EntityDetailType
	entityId: number
	entityName: string
}

export function EntityCorrectionListPage(props: EntityCorrectionListPageProps) {
	const { t } = useLingui()
	const detailRoute = () => entityDetailRoute(props.entityType)
	const editRoute = () => entityEditRoute(props.entityType)
	const entityLabel = () =>
		(
			{
				Artist: t`Artist`,
				Label: t`Label`,
				Release: t`Release`,
				Song: t`Song`,
				Tag: t`Tag`,
				Event: t`Event`,
			} satisfies Record<EntityDetailType, string>
		)[props.entityType]
	const historyQuery = useQuery(() => ({
		...entityCorrectionsOptions({
			path: entityPath(props.entityType, props.entityId),
		}),
		select: (response) => response.data,
		reconcile: false,
		throwOnError: true,
	}))

	return (
		<PageLayout styles={styles.pageLayout}>
			<div {...stylex.attrs(styles.root)}>
				<header {...stylex.attrs(styles.header)}>
					<p {...stylex.attrs(styles.description)}>
						{t`${{ entity: entityLabel() }} correction history`}
					</p>
					<h1 {...stylex.attrs(styles.title)}>{props.entityName}</h1>
					<div {...stylex.attrs(styles.actions)}>
						<Link
							class={stylex.attrs(link.base, link.withUnderline).class}
							to={detailRoute()}
							params={{ id: props.entityId.toString() }}
						>
							{t`Back to ${{ entity: entityLabel() }}`}
						</Link>
						<Link
							class={stylex.attrs(link.base, link.withUnderline).class}
							to={editRoute()}
							params={{ id: props.entityId.toString() }}
						>
							{t`Edit information`}
						</Link>
					</div>
				</header>
				<CorrectionHistorySection items={historyQuery.data ?? []} />
			</div>
		</PageLayout>
	)
}
