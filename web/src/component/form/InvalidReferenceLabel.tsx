import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"

import { ENTITY_TYPE_LABELS } from "~/domain/entity/constants"
import type { ReferenceType } from "~/hey-api"
import { palette } from "~/style/color/palette.stylex"
import { px } from "~/style/tokens.stylex"

export const invalidReferenceStyles = stylex.create({
	label: { color: palette.reimu[700], overflowWrap: "anywhere" },
	actions: {
		display: "flex",
		alignItems: "center",
		flexWrap: "wrap",
		columnGap: px[8],
		rowGap: px[4],
	},
})

export function useInvalidReferenceMessage() {
	const { t } = useLingui()
	return (type: ReferenceType, id: number) => {
		const entity = t(ENTITY_TYPE_LABELS[type]).toLowerCase()
		return `[${t`Invalid ${entity} reference`}#${id}]`
	}
}

export function InvalidReferenceLabel(props: {
	type: ReferenceType
	id: number
	readOnly?: boolean
}) {
	const invalidReferenceMessage = useInvalidReferenceMessage()
	return (
		<span
			{...stylex.attrs(invalidReferenceStyles.label)}
			data-invalid-reference={props.readOnly ? undefined : ""}
			tabIndex={props.readOnly ? undefined : -1}
		>
			{invalidReferenceMessage(props.type, props.id)}
		</span>
	)
}
