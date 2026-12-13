import { getErrors, useField } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import type { StyleXStyles } from "@stylexjs/stylex"

import { Location } from "~/component/form/Location"
import { ARTIST_START_LOCATION_LABELS } from "~/domain/artist/constants"

import { useArtistForm } from "../context"

export function ArtistFormLocationFields(props: { styles?: StyleXStyles }) {
	const { t } = useLingui()
	const { formStore, artistType } = useArtistForm()
	const startLocation = useField(formStore, {
		path: ["data", "start_location"],
	})
	const currentLocation = useField(formStore, {
		path: ["data", "current_location"],
	})

	return (
		<>
			<Location
				styles={props.styles}
				label={t(ARTIST_START_LOCATION_LABELS[artistType.input ?? "Unknown"])}
				value={startLocation.input}
				setValue={startLocation.onInput}
				error={(key) =>
					getErrors(formStore, { path: [...startLocation.path, key] })?.[0]
				}
			/>
			<Location
				styles={props.styles}
				label={t`Current Location`}
				value={currentLocation.input}
				setValue={currentLocation.onInput}
				error={(key) =>
					getErrors(formStore, { path: [...currentLocation.path, key] })?.[0]
				}
			/>
		</>
	)
}
