import * as stylex from "@stylexjs/stylex"
import { Show, untrack } from "solid-js"
import type { Accessor, JSX } from "solid-js"

import type { Reference } from "~/domain/shared/reference"
import type { CorrectionEditReferences } from "~/hey-api"

import {
	InvalidReferenceLabel,
	invalidReferenceStyles,
} from "./InvalidReferenceLabel"
import { REFERENCE_TYPES, useValidReference } from "./reference"

export function ReferenceValue<T extends { id: number }>(props: {
	group: keyof CorrectionEditReferences
	value: Reference<T> | undefined
	empty?: JSX.Element
	invalidAction?: JSX.Element
	readOnly?: boolean
	children: (value: Accessor<T>) => JSX.Element
}) {
	const group = untrack(() => props.group)
	const valid = useValidReference<T>(group, () => props.value)

	return (
		<Show
			when={valid()}
			fallback={
				<Show
					when={props.value}
					fallback={props.empty}
				>
					{(invalid) => (
						<span {...stylex.attrs(invalidReferenceStyles.actions)}>
							<InvalidReferenceLabel
								type={REFERENCE_TYPES[group]}
								id={invalid().id}
								readOnly={props.readOnly}
							/>
							{props.invalidAction}
						</span>
					)}
				</Show>
			}
		>
			{props.children}
		</Show>
	)
}
