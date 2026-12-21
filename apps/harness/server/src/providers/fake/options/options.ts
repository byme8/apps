import type { OptionValue, SessionOption } from "../../../protocol";
import { requireOption } from "../../checks";
import { AGENTS, DEFAULT, LARGE, MODELS, type Model, modesOf } from "./models";

export class Options {
  private model: Model = LARGE;
  private effort = "medium";
  private fast = false;
  private agent = DEFAULT;
  private currentMode = DEFAULT;

  get mode(): string {
    return this.currentMode;
  }

  list(): SessionOption[] {
    const options = [
      this.modelOption(),
      this.effortOption(),
      this.fastOption(),
      this.modeOption(),
      this.agentOption(),
    ];

    return options.filter((option) => option !== undefined);
  }

  set(id: string, value: OptionValue): void {
    requireOption(this.list(), id, value);

    if (typeof value === "boolean") {
      this.fast = value;
    } else {
      this.choose(id, value);
    }
  }

  setMode(mode: string): void {
    this.currentMode = mode;
  }

  private choose(id: string, value: string): void {
    switch (id) {
      case "model":
        this.setModel(MODELS.find((model) => model.value === value) ?? LARGE);
        break;
      case "effort":
        this.effort = value;
        break;
      case "mode":
        this.setMode(value);
        break;
      case "agent":
        this.agent = value;
        break;
    }
  }

  private setModel(model: Model): void {
    this.model = model;
    this.fast = this.fast && model.hasFast;

    if (model.efforts.length === 0) {
      this.effort = DEFAULT;
    }

    if (!modesOf(model).some(({ value }) => value === this.currentMode)) {
      this.currentMode = DEFAULT;
    }
  }

  private modelOption(): SessionOption {
    const values = MODELS.map(({ value, name, description = "" }) => ({
      value,
      name,
      description,
    }));

    return { id: "model", name: "Model", value: this.model.value, groups: [{ values }] };
  }

  private effortOption(): SessionOption | undefined {
    if (this.model.efforts.length === 0) {
      return undefined;
    }

    return {
      id: "effort",
      name: "Effort",
      description: "How hard the model thinks",
      value: this.effort,
      groups: [{ values: this.model.efforts }],
    };
  }

  private fastOption(): SessionOption | undefined {
    if (!this.model.hasFast) {
      return undefined;
    }

    return {
      id: "fast",
      name: "Fast mode",
      description: "Faster replies on the models that have it",
      value: this.fast,
      groups: [],
    };
  }

  private modeOption(): SessionOption {
    return {
      id: "mode",
      name: "Mode",
      description: "What it may do without asking",
      value: this.currentMode,
      groups: [{ values: modesOf(this.model) }],
    };
  }

  private agentOption(): SessionOption {
    return {
      id: "agent",
      name: "Agent",
      description: "The agent that leads the conversation",
      value: this.agent,
      groups: [{ values: AGENTS }],
    };
  }
}
