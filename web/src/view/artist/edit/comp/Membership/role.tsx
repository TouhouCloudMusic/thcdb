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
import { useQuery } from "@tanstack/solid-query"
import type { CreditRoleRef } from "@thc/api"
import { CheckIcon, Cross1Icon } from "@thc/icons/radix"
import { CreditRoleQueryOption } from "@thc/query"
import { debounce, id } from "@thc/toolkit"
import { createMemo, createSignal, For, Suspense } from "solid-js"
import type { JSX } from "solid-js"

import { Combobox } from "~/component/atomic/Combobox"
import { FormComp } from "~/component/atomic/form"
import { ReorderButtons } from "~/component/form/ReorderButtons"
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
			<span {...stylex.attrs(badgeStyles.roleName)}>{field.input?.name}</span>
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

	const SEARCH_DEBOUNCE_MS = 300

	const { formStore } = useArtistForm()

	const roles = useFieldArray(formStore, () => ({
		path: ["data", "memberships", props.membershipIndex, "roles"],
	}))

	const [searchTerm, setSearchTerm] = createSignal("")

	const searchTermTrimmed = createMemo(() => {
		const kw = searchTerm().trim()
		return kw.length > 1 ? kw : undefined
	})

	const setSearchTermDebounced = debounce(SEARCH_DEBOUNCE_MS, setSearchTerm)

	const isAvailableRole = (role: CreditRoleRef) =>
		!getInput(formStore, { path: roles.path }).some(
			(selected) => selected.id === role.id,
		)

	const rolesQuery = useQuery(() => ({
		...CreditRoleQueryOption.findByKeyword(searchTermTrimmed() ?? ""),
		placeholderData: id,
		enabled: Boolean(searchTermTrimmed()?.length),
	}))

	const options = createMemo(() => {
		const data = rolesQuery.data ?? []

		return data.filter(isAvailableRole)
	})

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
					options={options()}
					optionValue="id"
					optionTextValue="name"
					open={Boolean(options().length)}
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
									/>
								)}
							</For>
							<Combobox.MultiInput
								placeholder={t`Search roles...`}
								value={searchTerm()}
								aria-label={t`Search credit role`}
								styles={[styles.searchInput]}
								onInput={(e) => setSearchTermDebounced(e.currentTarget.value)}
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
