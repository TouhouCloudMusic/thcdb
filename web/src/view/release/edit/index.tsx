import { Field, createForm, getDeepErrors, getInput } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { JSX } from "solid-js"
import { createEffect, For, untrack } from "solid-js"

import { FormComp } from "~/component/atomic/form"
import { InputField } from "~/component/atomic/form/Input"
import { DateWithPrecision } from "~/component/form/DateWithPrecision"
import { ExternalLinksField } from "~/component/form/ExternalLinksField"
import { useArrayField } from "~/component/form/useArrayField"
import {
	createReleaseMutation,
	updateReleaseMutation,
	updateReleasePendingCorrectionMutation,
} from "~/hey-api/@tanstack/solid-query.gen"
import { FormPageLayout } from "~/layout/FormPageLayout"
import { formLayout } from "~/style/formLayout"
import { formStyles } from "~/style/primitives"
import { px } from "~/style/tokens.stylex"
import type { EntityFormProps } from "~/view/correction/model"
import { CorrectionFormActions } from "~/view/correction/submission/CorrectionFormActions"
import { CorrectionSubmissionError } from "~/view/correction/submission/CorrectionSubmissionError"
import { createEntityFormSubmit } from "~/view/correction/submission/form"
import { ArtistsField } from "~/view/entity/ArtistsField"
import { SearchTermsField } from "~/view/entity/SearchTermsField"

import { LocalizedTitlesField } from "./comp/LocalizedTitlesField"
import { ReleaseCatalogNumbersField } from "./comp/ReleaseCatalogNumbersField"
import { ReleaseCreditsField } from "./comp/ReleaseCreditsField"
import { ReleaseEventsField } from "./comp/ReleaseEventsField"
import { ReleaseTracksField } from "./comp/ReleaseTracksField"
import { ReleaseTypeField } from "./comp/ReleaseTypeField"
import { TitleField } from "./comp/TitleField"
import { TrackListConflict } from "./comp/TrackListConflict"
import { publishedTrackList } from "./load"
import { ReleaseFormSchema } from "./schema"
import type { ReleaseFormInput } from "./schema"

const styles = stylex.create({
	dateField: {
		display: "grid",
		gridTemplateColumns: "repeat(3, minmax(0, 1fr))",
		columnGap: px[8],
	},
	actions: { marginTop: px[48] },
})

type Props = EntityFormProps<ReleaseFormInput["data"]>

function FormContent(props: Props) {
	const { t } = useLingui()
	const form = createForm({
		schema: ReleaseFormSchema,
		initialInput: untrack(() =>
			props.type === "edit" ? props.initialInput : undefined,
		) ?? { data: { discs: [{ name: "" }] } },
	})

	const searchTerms = useArrayField(form, { path: ["data", "search_terms"] })
	const links = useArrayField(form, { path: ["data", "links"] })

	const published = untrack(() =>
		props.type === "edit" ? publishedTrackList(props.edit) : undefined,
	)
	const hasNoDiscs = () =>
		getInput(form, { path: ["data", "discs"] }).length === 0
	if (import.meta.env.DEV) {
		createEffect(() => {
			const val = getInput(form)
			console.log(val)
		})
	}

	const handleSubmitClick = () => {
		if (import.meta.env.DEV) {
			const errs = getDeepErrors(form)
			console.log(errs)
		}
	}

	const {
		CorrectionForm,
		formProps,
		EditField,
		reopenConflict,
		actionProps,
		submissionError,
	} = createEntityFormSubmit({
		form,
		entityType: "Release",
		target: props,
		references() {
			const {
				artists,
				credits,
				tracks,
				release_events,
				catalog_numbers,
				localized_titles,
			} = getInput(form).data
			return {
				artists: [
					...artists,
					...credits.map(({ artist }) => artist),
					...tracks.flatMap((track) => track.artists),
				],
				roles: credits.map(({ role }) => role),
				songs: tracks.map(({ song }) => song),
				languages: localized_titles.map(({ language }) => language),
				labels: catalog_numbers.map(({ label }) => label),
				events: release_events,
			}
		},
		mutations: {
			create: createReleaseMutation,
			submit: updateReleaseMutation,
			update: updateReleasePendingCorrectionMutation,
		},
	})

	function DateField(date: {
		path:
			| ["data", "release_date"]
			| ["data", "recording_period", "start" | "end"]
		label: string
	}) {
		return (
			<div {...stylex.attrs(styles.dateField)}>
				<label {...stylex.attrs(formStyles.label, formLayout.full)}>
					{date.label}
				</label>
				<Field
					of={form}
					path={date.path}
				>
					{(field) => (
						<>
							<DateWithPrecision
								value={field.input}
								setValue={field.onInput}
							/>
							<For each={field.errors}>
								{(error) => (
									<FormComp.ErrorMessage styles={formLayout.full}>
										{error}
									</FormComp.ErrorMessage>
								)}
							</For>
						</>
					)}
				</Field>
			</div>
		)
	}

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
				<div {...stylex.attrs(formLayout.main, formLayout.fields)}>
					<EditField field="title">
						<TitleField of={form} />
					</EditField>
					<EditField field="release_type">
						<ReleaseTypeField of={form} />
					</EditField>
					<EditField field="localized_titles">
						<LocalizedTitlesField of={form} />
					</EditField>
					<EditField field="search_terms">
						<SearchTermsField field={searchTerms} />
					</EditField>
				</div>

				<div {...stylex.attrs(formLayout.wide, formLayout.fields)}>
					<EditField field="release_date">
						<DateField
							path={["data", "release_date"]}
							label={t`Release date`}
						/>
					</EditField>
					<EditField field="recording_period">
						<DateField
							path={["data", "recording_period", "start"]}
							label={t`Recording start`}
						/>
						<DateField
							path={["data", "recording_period", "end"]}
							label={t`Recording end`}
						/>
					</EditField>
				</div>

				<div {...stylex.attrs(formLayout.main, formLayout.fields)}>
					<EditField field="artists">
						<ArtistsField
							of={form}
							variant="release"
						/>
					</EditField>
					<EditField field="catalog_numbers">
						<ReleaseCatalogNumbersField of={form} />
					</EditField>
					<EditField field="release_events">
						<ReleaseEventsField of={form} />
					</EditField>
					<EditField
						field={["discs", "tracks", "credits"]}
						disabled={hasNoDiscs()}
					>
						<TrackListConflict
							of={form}
							published={published}
							onLoad={() => reopenConflict("tracks")}
						/>
						<ReleaseTracksField of={form} />
						<ReleaseCreditsField of={form} />
					</EditField>
					<EditField field="links">
						<ExternalLinksField field={links} />
					</EditField>
				</div>

				<Field
					of={form}
					path={["description"]}
				>
					{(field) => (
						<InputField.Root styles={formLayout.wide}>
							<InputField.Label>{t`Correction Description`}</InputField.Label>
							<InputField.Textarea
								{...field.props}
								value={field.input}
							/>

							<For each={field.errors}>
								{(error) => <InputField.Error>{error}</InputField.Error>}
							</For>
						</InputField.Root>
					)}
				</Field>
				<CorrectionSubmissionError error={submissionError()} />
			</div>
			<CorrectionFormActions
				{...actionProps}
				styles={styles.actions}
				onSubmit={handleSubmitClick}
			/>
		</CorrectionForm>
	)
}

export function EditReleasePage(props: Props): JSX.Element {
	const { t } = useLingui()
	return (
		<FormPageLayout
			title={props.type === "new" ? "Create Release" : t`Edit Release`}
		>
			<FormContent {...props} />
		</FormPageLayout>
	)
}
