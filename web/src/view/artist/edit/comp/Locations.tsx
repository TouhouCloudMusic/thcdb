import { getErrors, useField } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"

import { Location } from "~/component/form/Location"
import { ARTIST_START_LOCATION_LABELS } from "~/domain/artist/constants"

import { useArtistForm } from "../context"

export function ArtistFormLocationField(props: {
	field: "start_location" | "current_location"
}) {
	const { t } = useLingui()
	const { formStore, artistType } = useArtistForm()
	const location = useField(formStore, () => ({
		path: ["data", props.field],
	}))

	return (
		<Location
			label={
				props.field === "start_location"
					? t(ARTIST_START_LOCATION_LABELS[artistType.input ?? "Unknown"])
					: t`Current Location`
			}
			value={location.input}
			setValue={location.onInput}
			error={(key) =>
				getErrors(formStore, { path: [...location.path, key] })?.[0]
			}
		/>
	)
}
