import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import { Cross1Icon } from "@thc/icons/radix"
import { Show } from "solid-js"

import { Button } from "~/component/atomic/button"
import { ReferenceValue } from "~/component/form/ReferenceValue"
import type { Reference } from "~/domain/shared/reference"
import type { SimpleArtist, CreditRoleRef } from "~/hey-api"
import { colors } from "~/style/tokens.stylex"

const styles = stylex.create({
	placeholder: { color: colors.textTertiary },
	name: { color: colors.textPrimary },
})

export function CreditReferenceName(props: {
	group: "artists" | "roles"
	value: Reference<SimpleArtist | CreditRoleRef> | undefined
	onRemoveRole?: () => void
	readOnly?: boolean
}) {
	const { t } = useLingui()
	return (
		<ReferenceValue
			group={props.group}
			value={props.value}
			readOnly={props.readOnly}
			empty={
				<span {...stylex.attrs(styles.placeholder)}>
					{props.group === "artists" ? t`Select artist` : t`Select role`}
				</span>
			}
			invalidAction={
				<Show when={props.onRemoveRole}>
					<Button
						type="button"
						aria-label={t`Remove role`}
						onClick={props.onRemoveRole}
						appearance="ghost"
						tone="gray"
						size="sm"
					>
						<Button.Icon>
							<Cross1Icon />
						</Button.Icon>
					</Button>
				</Show>
			}
		>
			{(value) => <span {...stylex.attrs(styles.name)}>{value().name}</span>}
		</ReferenceValue>
	)
}
