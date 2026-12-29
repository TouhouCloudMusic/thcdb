import { getInput } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import { ArrowLeftIcon } from "@thc/icons/radix"
import type { JSX } from "solid-js"
import { Show, untrack } from "solid-js"

import { Button } from "~/component/atomic/button"
import { ExternalLinksField } from "~/component/form/ExternalLinksField"
import { useArrayField } from "~/component/form/useArrayField"
import {
	createArtistMutation,
	upsertArtistCorrectionMutation,
	updateArtistPendingCorrectionMutation,
} from "~/hey-api/@tanstack/solid-query.gen"
import { PageLayout } from "~/layout/PageLayout"
import { palette } from "~/style/color/palette.stylex"
import { px } from "~/style/tokens.stylex"
import * as typography from "~/style/typography"
import type { EntityFormProps } from "~/view/correction/model"
import { CorrectionFormActions } from "~/view/correction/submission/CorrectionFormActions"
import { createEntityFormSubmit } from "~/view/correction/submission/form"

import { ArtistFormAliasesField } from "./comp/Aliases"
import { ArtistFormNameField } from "./comp/ArtistName"
import { ArtistFormArtistTypeField } from "./comp/ArtistType"
import { ArtistFormDateFields } from "./comp/Date"
import { ArtistFormActions } from "./comp/FormActions"
import { ArtistFormLocalizedNames } from "./comp/LocalizedNames"
import { ArtistFormLocationField } from "./comp/Locations"
import { ArtistFormMembership } from "./comp/Membership"
import { ArtistFormTextAliases } from "./comp/TextAliases"
import { ArtistFormProvider, createArtistFormController } from "./context"
import type { ArtistFormInput } from "./schema"

const styles = stylex.create({
	page: {
		display: "grid",
		gridTemplateRows: "auto 1fr auto",
	},
	pageHeader: {
		borderBottomWidth: 1,
		borderBottomStyle: "solid",
		borderColor: palette.slate[300],
		padding: px[32],
	},
	headerContent: {
		display: "flex",
		alignItems: "center",
		gap: px[16],
	},
	backButton: {
		width: px[24],
		height: px[24],
		padding: 0,
	},
	backIcon: {
		width: px[24],
		height: px[24],
	},
	form: {
		display: "flex",
		flexGrow: 1,
		flexDirection: "column",
	},
	fields: {
		display: "flex",
		flexDirection: "column",
		padding: px[32],
		paddingBottom: 0,
		rowGap: px[32],
	},
	field: {
		width: px[384],
		maxWidth: `calc(100vw - ${px[64]})`,
	},
})

type Props = EntityFormProps<ArtistFormInput["data"]>

function PageHeader(props: { type: Props["type"] }) {
	const { t } = useLingui()
	return (
		<div {...stylex.attrs(styles.pageHeader)}>
			<div {...stylex.attrs(styles.headerContent)}>
				<Button
					onClick={() => {
						history.back()
					}}
					appearance="ghost"
					tone="gray"
					size="sm"
					styles={styles.backButton}
				>
					<Button.Icon>
						<ArrowLeftIcon {...stylex.attrs(styles.backIcon)} />
					</Button.Icon>
				</Button>
				<h1 {...stylex.attrs(typography.heading.md)}>
					<Show
						when={props.type === "new"}
						fallback={t`Edit Artist`}
					>
						{t`Create Artist`}
					</Show>
				</h1>
			</div>
		</div>
	)
}

export function EditArtistPage(props: Props): JSX.Element {
	const controller = createArtistFormController({
		get artistId() {
			return props.type === "edit" ? props.entityId : undefined
		},
		initialInput: untrack(() =>
			props.type === "edit" ? props.initialInput : undefined,
		) ?? {
			data: {
				artist_type: "Unknown",
				localized_names: [],
				aliases: [],
				text_aliases: [],
				links: [],
				memberships: [],
			},
		},
	})
	const form = controller.formStore
	const links = useArrayField(form, { path: ["data", "links"] })

	const {
		CorrectionForm,
		formProps,
		EditField,
		showField,
		actionProps,
		submissionError,
	} = createEntityFormSubmit({
		form,
		entityType: "Artist",
		target: props,
		references() {
			const { aliases, memberships, localized_names } = getInput(form).data
			return {
				artists: [...aliases, ...memberships.map(({ artist }) => artist)],
				roles: memberships.flatMap(({ roles }) => roles),
				languages: localized_names?.map(({ language }) => language) ?? [],
			}
		},
		mutations: {
			create: createArtistMutation,
			submit: upsertArtistCorrectionMutation,
			update: updateArtistPendingCorrectionMutation,
		},
	})

	return (
		<PageLayout styles={[styles.page]}>
			<PageHeader type={props.type} />
			<ArtistFormProvider value={controller}>
				<CorrectionForm
					of={form}
					{...stylex.attrs(styles.form)}
					{...formProps}
					resetForm={controller.reset}
				>
					<div {...stylex.attrs(styles.fields)}>
						<EditField field="name">
							<ArtistFormNameField />
						</EditField>

						<Show when={showField("artist_type")}>
							<ArtistFormArtistTypeField />
						</Show>

						<EditField field="localized_names">
							<ArtistFormLocalizedNames />
						</EditField>

						<EditField field="aliases">
							<ArtistFormAliasesField styles={styles.field} />
						</EditField>

						<EditField field="text_aliases">
							<ArtistFormTextAliases styles={styles.field} />
						</EditField>

						<EditField field="dates">
							<ArtistFormDateFields />
						</EditField>

						<EditField field="start_location">
							<ArtistFormLocationField field="start_location" />
						</EditField>
						<EditField field="current_location">
							<ArtistFormLocationField field="current_location" />
						</EditField>

						<EditField field={["artist_type", "memberships"]}>
							<ArtistFormMembership />
						</EditField>

						<EditField field="links">
							<ExternalLinksField
								field={links}
								styles={styles.field}
							/>
						</EditField>

						<ArtistFormActions error={submissionError()} />
					</div>
					<CorrectionFormActions {...actionProps} />
				</CorrectionForm>
			</ArtistFormProvider>
		</PageLayout>
	)
}
