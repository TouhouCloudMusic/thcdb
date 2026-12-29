import { getDeepErrorEntries } from "@formisch/solid"
import type { FormStore } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import { useBlocker, useNavigate } from "@tanstack/solid-router"
import { createEffect, createMemo, on } from "solid-js"

import { createReferenceValidation } from "~/view/entity/InvalidReference"
import type { FormReferences } from "~/view/entity/InvalidReference"

import { createConflictResolution } from "../CorrectionMerge"
import type { EntityDetailType } from "../entityMap"
import type { Submission, SubmissionTarget } from "../model"
import { createSubmission } from "./mutation"
import type { SubmissionMutations } from "./mutation"

export function useUnsavedChanges(hasChanges: () => boolean) {
	const { t } = useLingui()
	useBlocker({
		shouldBlockFn() {
			return (
				hasChanges()
				&& !globalThis.confirm(
					t`Are you sure you want to leave this page? Your changes will be lost.`,
				)
			)
		},
	})
}

type EntityFormSubmitConfig<
	Entity extends EntityDetailType,
	Data extends object,
> = {
	form: FormStore
	entityType: Entity
	target: SubmissionTarget
	references: () => FormReferences
	mutations: SubmissionMutations<Data>
}

export function createEntityFormSubmit<
	Entity extends EntityDetailType,
	Data extends object,
>(config: EntityFormSubmitConfig<Entity, Data>) {
	const navigator = useNavigate()
	const references = createReferenceValidation(
		config.target.type === "edit" ? config.target.edit.references : undefined,
		config.references,
	)
	const submission = createSubmission(
		config.entityType,
		config.target,
		config.mutations,
		references.reportInvalid,
	)

	createEffect(
		on(submission.correctionId, (correctionId) => {
			if (correctionId === undefined) return
			void navigator({
				to: "/correction/$id",
				params: { id: correctionId.toString() },
			})
		}),
	)

	const { target } = config
	const revision =
		target.type === "edit" && target.edit.kind !== "New"
			? target.edit
			: undefined
	const hasInvalidReferences = () => references.count() > 0
	const outdated = revision?.kind === "Outdated" ? revision : undefined
	const revealErrors = createMemo<boolean>((revealed) => {
		if (!outdated?.merge.conflicts.length || !config.form.isSubmitted)
			return false
		if (
			revealed
			|| hasInvalidReferences()
			|| submission.submissionError()?.kind === "InvalidInput"
		)
			return true
		if (config.form.isValid) return false
		return getDeepErrorEntries(config.form).some(
			({ path }) =>
				path[0] === "data"
				&& !outdated.merge.conflicts.some(({ fields }) =>
					fields.some((field) => field === path.at(1)),
				),
		)
	}, false)
	const conflicts = createConflictResolution<Entity>(
		outdated,
		hasInvalidReferences,
		revealErrors,
	)
	const hasLocalChanges = revision?.hasLocalChanges ?? false
	useUnsavedChanges(
		() =>
			(config.form.isDirty || hasLocalChanges || conflicts.hasResolutions())
			&& !submission.isSuccess(),
	)

	const handleSubmit = (data: Submission<Data>) => {
		if (
			conflicts.hasUnresolved()
			|| references.count() > 0
			|| submission.isPending()
			|| submission.isSuccess()
		)
			return
		submission.submit(data)
	}

	return {
		CorrectionForm: references.CorrectionForm,
		formProps: {
			get inert() {
				return revision !== undefined && submission.isPending()
			},
			onSubmit: handleSubmit,
			onReset: conflicts.reset,
		},
		EditField: conflicts.EditField,
		showField: conflicts.showField,
		reopenConflict: conflicts.reopen,
		actionProps: {
			get focusErrors() {
				return (
					Boolean(outdated?.merge.conflicts.length)
					&& config.form.isSubmitted
					&& (!config.form.isValid || hasInvalidReferences())
				)
			},
			get submitting() {
				return config.form.isSubmitting || submission.isPending()
			},
			preview: submission.preview && {
				...submission.preview,
				hasUnresolved: conflicts.hasUnresolved,
				resolving: conflicts.resolving,
				editAll: conflicts.editAll,
			},
		},
		submissionError: submission.submissionError,
	}
}
