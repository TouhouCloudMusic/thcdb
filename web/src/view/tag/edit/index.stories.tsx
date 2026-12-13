import { createForm, getInput } from "@formisch/solid"
import { useMutation } from "@tanstack/solid-query"
import type { Tag } from "@thc/api"
import type { TagMutation } from "@thc/query"
import { onMount } from "solid-js"
import type { Meta, StoryObj } from "storybook-solidjs-vite"
import * as v from "valibot"

import { withEntityDetailStoryState } from "~/storybook/entityDetail"
import { StoryLayout, withStoryRouter } from "~/utils/adapter/storybook"
import { mockCorrectionEdit } from "~/view/entity/test/editor"

import { EditTagPage } from "."
import { TagFormDesc } from "./comp/TagFormActions"
import { TagFormProvider } from "./context"
import { toTagFormInitValue } from "./hook/init"
import { TagFormSchema } from "./schema"

const TAG: Tag = {
	id: 72,
	name: "Touhou arrangement",
	type: "Scene",
	short_description: "东方音乐改编作品。",
	description: "基于东方 Project 原曲的同人音乐。",
	alt_names: [{ id: 1, name: "東方アレンジ" }],
	relations: [],
}

const candidate = {
	name: TAG.name,
	type: TAG.type,
	description: TAG.description,
	short_description: TAG.short_description,
	alt_names: ["東方アレンジ"],
	relations: [],
}
const edit = mockCorrectionEdit(candidate)
const meta = {
	title: "View/Tag/Edit",
	component: EditTagPage,
	decorators: [withEntityDetailStoryState, withStoryRouter],
	parameters: { layout: StoryLayout.FullScreen },
	args: { type: "edit", entity: TAG, edit, initialData: candidate },
} satisfies Meta<typeof EditTagPage>

export default meta
type Story = StoryObj<typeof meta>
export const Default: Story = {}

function SubmissionErrorSection() {
	const initialInput = toTagFormInitValue({
		type: "edit",
		entity: TAG,
		edit,
		initialData: candidate,
	})
	const form = createForm({ schema: TagFormSchema, initialInput })
	type Mutation = ReturnType<typeof TagMutation.getInstance>
	const mutation = useMutation<
		NonNullable<Mutation["data"]>,
		Error,
		Parameters<Mutation["mutate"]>[0]
	>(() => ({
		mutationFn: () =>
			Promise.reject(new Error("Failed to save the correction.")),
	}))
	onMount(() =>
		mutation.mutate({
			type: "Update",
			id: TAG.id,
			data: {
				...v.parse(TagFormSchema, getInput(form)),
				baseline_snapshot: edit.baseline_snapshot,
			},
		}),
	)
	return (
		<TagFormProvider value={{ formStore: form, tag: TAG }}>
			<TagFormDesc mutation={mutation} />
		</TagFormProvider>
	)
}

export const SubmissionError: Story = {
	render: () => <SubmissionErrorSection />,
	parameters: { layout: StoryLayout.Padded },
}
