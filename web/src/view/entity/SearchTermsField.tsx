import { useLingui } from "@lingui/solid/macro"
import type { StyleXStyles } from "@stylexjs/stylex"

import { TextListField } from "~/component/form/TextListField"
import type { ArrayField } from "~/component/form/types"

export function SearchTermsField(props: {
	field: ArrayField<string>
	styles?: StyleXStyles
}) {
	const { t } = useLingui()

	return (
		<TextListField
			field={props.field}
			label={t`Search terms`}
			inputLabel={t`Search term`}
			addLabel={t`Add search term`}
			removeLabel={t`Remove search term`}
			styles={props.styles}
		/>
	)
}
