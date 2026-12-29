import {
	getDeepErrorEntries,
	getInput,
	insert,
	move,
	remove,
	setInput,
	useField,
	useFieldArray,
} from "@formisch/solid"
import type { FormStore } from "@formisch/solid"

import { ArtistCreditList } from "~/component/form/ArtistCreditList"

import type { ReleaseFormSchema } from "../release/edit/schema"
import type { SongFormSchema } from "../song/edit/schema"

export function ArtistsField(props: {
	of: FormStore<typeof SongFormSchema | typeof ReleaseFormSchema>
	variant: "song" | "release"
}) {
	const artists = useFieldArray(() => props.of, { path: ["data", "artists"] })

	return (
		<ArtistCreditList
			variant={props.variant}
			items={artists.items}
			selected={getInput(props.of, { path: artists.path })}
			errors={getDeepErrorEntries(props.of, { path: artists.path })}
			fieldAt={(index, key) =>
				useField(
					() => props.of,
					() => ({ path: [...artists.path, index(), key] }),
				)
			}
			onAdd={(initialInput) =>
				insert(props.of, { path: artists.path, initialInput })
			}
			onReplace={(index, input) =>
				setInput(props.of, { path: [...artists.path, index], input })
			}
			onMove={(from, to) => move(props.of, { path: artists.path, from, to })}
			onRemove={(at) => remove(props.of, { path: artists.path, at })}
		/>
	)
}
