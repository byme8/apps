import type { Row } from "../../link/types";
import { CopyReply } from "./CopyReply";
import { Posted } from "./Posted";
import { Receipt } from "./Receipt";

type FootProps = { row: Extract<Row, { kind: "text" }> };

export function MessageFoot({ row: { text, receipt, at } }: FootProps) {
  return (
    <div className="flex items-center">
      {receipt && <Receipt receipt={receipt} />}
      {at !== undefined && <Posted at={at} />}
      {text !== "" && <CopyReply text={text} what="Copy the message" />}
    </div>
  );
}
