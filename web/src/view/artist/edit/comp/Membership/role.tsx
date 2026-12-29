import {
	getDeepErrors,
	getInput,
	insert,
	move,
	remove,
	useField,
	useFieldArray,
} from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { CreditRoleRef } from "@thc/api"
import { CheckIcon, Cross1Icon, Pencil1Icon } from "@thc/icons/radix"
import { For, Suspense } from "solid-js"
import type { JSX } from "solid-js"

import { Combobox } from "~/component/atomic/Combobox"
import { FormComp } from "~/component/atomic/form"
import { ReferenceValue } from "~/component/form/ReferenceValue"
import { ReorderButtons } from "~/component/form/ReorderButtons"
import { CreditRoleSearchDialog } from "~/component/form/SearchDialog"
import { useCreditRoleSearch } from "~/component/form/SearchDialog/useCreditRoleSearch"
import { palette } from "~/style/color/palette.stylex"
import { radius, px } from "~/style/tokens.stylex"

import { useArtistForm } from "../../context"

const styles = stylex.create({
	roleInput: {
		display: "flex",
		flexDirection: "row",
		flexWrap: "wrap",
		gap: px[4],
		padding: px[4],
	},
	searchInput: {
		flex: "1",
		paddingLeft: px[4],
	},
})

const badgeStyles = stylex.create({
	role: {
		display: "flex",
		alignItems: "center",
		maxWidth: "100%",
		overflowWrap: "anywhere",
		borderRadius: radius.sm,
		borderWidth: 1,
		borderStyle: "solid",
		borderColor: {
			default: palette.slate[300],
			":hover": { default: null, "@media (hover: hover)": palette.reimu[600] },
		},
		paddingInline: px[8],
		paddingBlock: px[4],
	},
	roleName: { marginInlineStart: 0, marginInlineEnd: px[4] },
	removeIcon: {
		color: palette.slate[600],
	},
	icon: {
		width: px[16],
		height: px[16],
	},
})

function RoleBadge(props: {
	membershipIndex: number
	index: number
	count: number
	isAvailableRole: (role: CreditRoleRef) => boolean
}) {
	const { t } = useLingui()
	const { formStore } = useArtistForm()

	const field = useField(formStore, () => ({
		path: ["data", "memberships", props.membershipIndex, "roles", props.index],
	}))

	const removeRole = () =>
		remove(formStore, {
			path: ["data", "memberships", props.membershipIndex, "roles"],
			at: props.index,
		})

	return (
		<li {...stylex.attrs(badgeStyles.role)}>
			<ReferenceValue
				group="roles"
				value={field.input}
				invalidAction={
					<CreditRoleSearchDialog
						onSelect={field.onInput}
						filter={props.isAvailableRole}
						icon={
							<Pencil1Icon
								aria-label={t`Search Role`}
								{...stylex.attrs(badgeStyles.icon)}
							/>
						}
					/>
				}
			>
				{(value) => (
					<span {...stylex.attrs(badgeStyles.roleName)}>{value().name}</span>
				)}
			</ReferenceValue>
			<ReorderButtons
				index={props.index}
				count={props.count}
				onMove={(from, to) =>
					move(formStore, {
						path: ["data", "memberships", props.membershipIndex, "roles"],
						from,
						to,
					})
				}
			/>
			<button
				type="button"
				{...stylex.attrs(badgeStyles.removeIcon)}
				aria-label={t`Remove role`}
				title={t`Remove role`}
				onClick={removeRole}
			>
				<Cross1Icon {...stylex.attrs(badgeStyles.icon)} />
			</button>
		</li>
	)
}

export function MembershipRoleField(props: {
	membershipIndex: number
}): JSX.Element {
	const { t } = useLingui()

	const { formStore } = useArtistForm()

	const roles = useFieldArray(formStore, () => ({
		path: ["data", "memberships", props.membershipIndex, "roles"],
	}))

	const isAvailableRole = (role: CreditRoleRef) =>
		!getInput(formStore, { path: roles.path }).some(
			(selected) => selected.id === role.id,
		)

	const { searchKeyword, onInput, items } = useCreditRoleSearch(
		() => isAvailableRole,
	)

	const addRole = (role: CreditRoleRef) => {
		if (!isAvailableRole(role)) return

		insert(formStore, {
			path: roles.path,
			initialInput: role,
		})
	}

	return (
		<div>
			<Suspense>
				<Combobox.Root
					options={items()}
					optionValue="id"
					optionTextValue="name"
					open={Boolean(items().length)}
					onChange={(role) => {
						if (role) {
							addRole(role)
						}
					}}
					itemComponent={(itemProps) => (
						<Combobox.Item item={itemProps.item}>
							<Combobox.ItemLabel>
								{itemProps.item.rawValue.name}
							</Combobox.ItemLabel>
							<Combobox.ItemIndicator>
								<CheckIcon />
							</Combobox.ItemIndicator>
						</Combobox.Item>
					)}
				>
					<Combobox.Control>
						<Combobox.MultiInputContainer styles={[styles.roleInput]}>
							<For each={roles.items}>
								{(_, index) => (
									<RoleBadge
										membershipIndex={props.membershipIndex}
										index={index()}
										count={roles.items.length}
										isAvailableRole={isAvailableRole}
									/>
								)}
							</For>
							<Combobox.MultiInput
								placeholder={t`Search roles...`}
								value={searchKeyword()}
								aria-label={t`Search credit role`}
								styles={[styles.searchInput]}
								onInput={(e) => onInput(e.currentTarget.value)}
							/>
						</Combobox.MultiInputContainer>
					</Combobox.Control>

					<Combobox.Portal>
						<Combobox.Content>
							<Combobox.Listbox />
						</Combobox.Content>
					</Combobox.Portal>
				</Combobox.Root>
			</Suspense>
			<For each={getDeepErrors(formStore, { path: roles.path })}>
				{(error) => <FormComp.ErrorMessage>{error}</FormComp.ErrorMessage>}
			</For>
		</div>
	)
}
