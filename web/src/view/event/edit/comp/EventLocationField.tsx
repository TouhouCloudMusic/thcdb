import { getErrors, useField } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import type { StyleXStyles } from "@stylexjs/stylex"

import { Location } from "~/component/form/Location"

import { useEventForm } from "../context"

type Props = {
	styles?: StyleXStyles
}

export function EventLocationField(props: Props) {
	const { t } = useLingui()
	const { formStore } = useEventForm()
	const location = useField(formStore, { path: ["data", "location"] })

	return (
		<Location
			styles={props.styles}
			label={t`Location`}
			value={location.input}
			setValue={location.onInput}
			error={(key) =>
				getErrors(formStore, { path: [...location.path, key] })?.[0]
			}
		/>
	)
}
