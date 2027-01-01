import { FileLink } from "../../panel/FileLink";
import { pathIn, titleOf, type ToolRow as Row } from "./words";

function Title({ row: { title, path, file } }: { row: Row }) {
  const place = path === null && file !== null ? pathIn(title, file) : null;

  if (!place || file === null) {
    return title;
  }

  return (
    <>
      {title.slice(0, place.start)}
      <FileLink path={file}>{title.slice(place.start, place.end)}</FileLink>
      {title.slice(place.end)}
    </>
  );
}

export function Label({ row }: { row: Row }) {
  const { path, file } = row;

  return (
    <span className="readable cursor-pointer">
      <Title row={{ ...row, title: titleOf(row) }} />
      {path !== null && (
        <span className="ms-2">
          {file === null ? path : <FileLink path={file}>{path}</FileLink>}
        </span>
      )}
    </span>
  );
}
