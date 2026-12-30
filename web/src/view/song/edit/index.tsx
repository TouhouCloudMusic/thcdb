import { Field, createForm, getDeepErrors, getInput } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { JSX } from "solid-js"
import { createEffect, Show, untrack } from "solid-js"

import { InputField } from "~/component/atomic/form/Input"
import { ExternalLinksField } from "~/component/form/ExternalLinksField"
import { useArrayField } from "~/component/form/useArrayField"
import {
	createSongMutation,
	updateSongMutation,
	updateSongPendingCorrectionMutation,
} from "~/hey-api/@tanstack/solid-query.gen"
import { FormPageLayout } from "~/layout/FormPageLayout"
import { formLayout } from "~/style/formLayout"
import type { EntityFormProps } from "~/view/correction/model"
import { CorrectionFormActions } from "~/view/correction/submission/CorrectionFormActions"
import { CorrectionSubmissionError } from "~/view/correction/submission/CorrectionSubmissionError"
import { createEntityFormSubmit } from "~/view/correction/submission/form"
import { ArtistsField } from "~/view/entity/ArtistsField"
import { SearchTermsField } from "~/view/entity/SearchTermsField"

import { SongCreditsField } from "./comp/SongCreditsField"
import { SongLanguagesField } from "./comp/SongLanguagesField"
import { SongLocalizedTitlesField } from "./comp/SongLocalizedTitlesField"
import { SongRelationsField } from "./comp/SongRelationsField"
import { SongTitleField } from "./comp/SongTitleField"
import { SongFormSchema } from "./schema"
import type { SongFormInput } from "./schema"

type Props = EntityFormProps<SongFormInput["data"]>

function FormContent(props: Props) {
	const { t } = useLingui()
	const form = createForm({
		schema: SongFormSchema,
		initialInput: untrack(() =>
			props.type === "edit" ? props.initialInput : undefined,
		) ?? { data: { links: [] } },
	})

	const searchTerms = useArrayField(form, { path: ["data", "search_terms"] })
	const links = useArrayField(form, { path: ["data", "links"] })

	if (import.meta.env.DEV) {
		createEffect(() => {
			const val = getInput(form)
			console.log(val)
		})
	}

	const { CorrectionForm, formProps, EditField, actionProps, submissionError } =
		createEntityFormSubmit({
			form,
			entityType: "Song",
			target: props,
			references() {
				const { artists, credits, languages, localized_titles, relations } =
					getInput(form).data
				return {
					artists: [...artists, ...credits.map(({ artist }) => artist)],
					roles: credits.map(({ role }) => role),
					languages: [
						...languages,
						...localized_titles.map(({ language }) => language),
					],
					songs: relations.map(({ song }) => song),
				}
			},
			mutations: {
				create: createSongMutation,
				submit: updateSongMutation,
				update: updateSongPendingCorrectionMutation,
			},
		})

	return (
		<CorrectionForm
			of={form}
			{...formProps}
		>
			<div
				{...stylex.attrs(
					formLayout.grid,
					actionProps.preview?.resolving() && formLayout.conflicts,
				)}
			>
				<EditField
					field="title"
					styles={formLayout.main}
				>
					<SongTitleField
						of={form}
						styles={formLayout.main}
					/>
				</EditField>
				<div {...stylex.attrs(formLayout.main, formLayout.fields)}>
					<EditField field="artists">
						<ArtistsField
							of={form}
							variant="song"
						/>
					</EditField>
					<EditField field="languages">
						<SongLanguagesField of={form} />
					</EditField>
					<EditField field="localized_titles">
						<SongLocalizedTitlesField of={form} />
					</EditField>
					<EditField field="search_terms">
						<SearchTermsField field={searchTerms} />
					</EditField>
					<EditField field="credits">
						<SongCreditsField of={form} />
					</EditField>
					<EditField field="links">
						<ExternalLinksField field={links} />
					</EditField>
				</div>
				<div {...stylex.attrs(formLayout.side, formLayout.fields)}>
					<EditField field="relations">
						<SongRelationsField
							of={form}
							currentSongId={props.type === "edit" ? props.entityId : undefined}
						/>
					</EditField>
				</div>
				<Show when={props.type === "edit"}>
					<Field
						of={form}
						path={["description"]}
					>
						{(field) => (
							<InputField.Root styles={formLayout.full}>
								<InputField.Label>{t`Correction Description`}</InputField.Label>
								<InputField.Textarea
									{...field.props}
									value={field.input}
								/>
								<InputField.Error>{field.errors?.[0]}</InputField.Error>
							</InputField.Root>
						)}
					</Field>
				</Show>
				<CorrectionSubmissionError error={submissionError()} />
			</div>
			<CorrectionFormActions
				{...actionProps}
				onSubmit={() => {
					if (import.meta.env.DEV) {
						const errs = getDeepErrors(form)
						console.log(errs)
					}
				}}
			/>
		</CorrectionForm>
	)
}

export function EditSongPage(props: Props): JSX.Element {
	const { t } = useLingui()
	return (
		<FormPageLayout title={props.type === "new" ? "Create Song" : t`Edit Song`}>
			<FormContent {...props} />
		</FormPageLayout>
	)
}
