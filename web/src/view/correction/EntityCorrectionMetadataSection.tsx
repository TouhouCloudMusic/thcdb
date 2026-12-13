import { Trans } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import { Link } from "@tanstack/solid-router"
import { pipe } from "@thc/toolkit"
import { ArrExt } from "@thc/toolkit/data"

import { buttonStyleAttrs } from "~/component/atomic/button"
import type { CorrectionHistoryItem } from "~/hey-api"
import { px } from "~/style/tokens.stylex"

import { EntityContributors } from "./EntityContributors"
import { entityCorrectionsRoute } from "./entityMap"
import type { EntityDetailType } from "./entityMap"

const styles = stylex.create({
	root: {
		display: "grid",
		gridAutoRows: `minmax(${px[32]}, auto)`,
		paddingTop: 0,
		paddingRight: 0,
		paddingBottom: 0,
		paddingLeft: 0,
	},
	actions: {
		display: "flex",
		flexWrap: "wrap",
		alignItems: "center",
		gap: px[4],
	},
	action: {
		height: px[32],
		paddingBlock: 0,
	},
})

type EntityCorrectionMetadataSectionProps = {
	entityType: EntityDetailType
	entityId: number
	correctionHistory: CorrectionHistoryItem[]
}

export function EntityCorrectionMetadataSection(
	props: EntityCorrectionMetadataSectionProps,
) {
	const correctionsRoute = () => entityCorrectionsRoute(props.entityType)

	return (
		<div {...stylex.attrs(styles.root)}>
			<EntityContributors
				contributors={pipe(
					props.correctionHistory,
					ArrExt.mapOrDefault((item) => item.author),
					ArrExt.dedupeByKey("id"),
				)}
			/>
			{/* TODO: Improve button style */}
			<div {...stylex.attrs(styles.actions)}>
				<Link
					to={correctionsRoute()}
					params={{ id: props.entityId.toString() }}
					{...buttonStyleAttrs({
						appearance: "outline",
						size: "sm",
						styles: styles.action,
					})}
				>
					<Trans>Corrections · {props.correctionHistory.length}</Trans>
				</Link>
			</div>
		</div>
	)
}
