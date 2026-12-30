import { useLingui } from "@lingui/solid/macro"
import type { StyleXStyles } from "@stylexjs/stylex"

import { TextListField } from "./TextListField"
import type { ArrayField } from "./types"

export function ExternalLinksField(props: {
	field: ArrayField<string>
	styles?: StyleXStyles
}) {
	const { t } = useLingui()

	return (
		<TextListField
			field={props.field}
			label={t`Links`}
			inputLabel={t`URL`}
			inputMode="url"
			addLabel={t`Add link`}
			removeLabel={t`Remove link`}
			styles={props.styles}
		/>
	)
}
